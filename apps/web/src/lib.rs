//! The site and its API. It is a program apart from the game: it reads the
//! catalogs that it was built with and the database of the game, where it writes
//! only for the accounts. Its addresses are in `docs/designs/api.md`.

mod account;
mod market;
mod site;
mod wiki;

use std::{path::Path, str::FromStr, sync::Arc, time::Duration};

use axum::{
    Json, Router,
    extract::{Request, State},
    http::{HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{any, get},
};
use drago_server::{accounts::origin, limits::Limit};
use serde::Serialize;
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
};

/// Connections to the database, at most: the game comes first.
const CONNECTIONS: u32 = 4;
/// Connections that can write, at most: only for the accounts.
const WRITING: u32 = 2;
/// Shorter than [`PATIENCE`], so that who asks learns why.
const ACQUIRE: Duration = Duration::from_secs(2);
/// Longest time for a request.
const PATIENCE: Duration = Duration::from_secs(5);
/// Requests from the same address in a minute.
const MOST_REQUESTS: u32 = 120;

/// A pool that connects only when somebody asks: the wiki works without the
/// database. It cannot write to it.
pub fn pool(url: &str) -> Result<PgPool, sqlx::Error> {
    let options = options(url)?.options([("default_transaction_read_only", "on")]);
    Ok(lazy(CONNECTIONS, options))
}

/// A pool like [`pool()`] that can write, for the accounts.
pub fn writing_pool(url: &str) -> Result<PgPool, sqlx::Error> {
    Ok(lazy(WRITING, options(url)?))
}

fn options(url: &str) -> Result<PgConnectOptions, sqlx::Error> {
    // A query that nobody waits for any more must not go on.
    Ok(PgConnectOptions::from_str(url)?.options([("statement_timeout", "5s")]))
}

fn lazy(connections: u32, options: PgConnectOptions) -> PgPool {
    PgPoolOptions::new()
        .max_connections(connections)
        .acquire_timeout(ACQUIRE)
        .connect_lazy_with(options)
}

/// Every address: the API under `/api`, and the pages of the site in `site`.
/// `pool` comes from [`pool()`] and `writer` from [`writing_pool`].
pub fn router(pool: PgPool, writer: PgPool, site: &Path) -> Router {
    // Shared, so that every address of the API counts together.
    let limit = Arc::new(Limit::new(MOST_REQUESTS, Duration::from_secs(60)));
    // The nest does not take the address with only the slash.
    let slash = guarded(Router::new().route("/api/", any(not_found)), &limit);
    site::router(site)
        .merge(slash)
        .nest("/api", api(pool, writer, &limit))
        // The last layer is the first to see a request.
        .layer(CompressionLayer::new())
        .layer(middleware::map_response(secured))
}

fn api(pool: PgPool, writer: PgPool, limit: &Arc<Limit>) -> Router {
    let wiki = Arc::new(wiki::Page::new());
    let markets = Arc::new(market::Markets::new(pool));
    // Only what everybody can read is open to other sites.
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET]);
    let open = Router::new()
        .route("/v1/wiki", get(wiki::serve).with_state(wiki))
        .route(
            "/v1/market/{market}",
            get(market::overview).with_state(markets.clone()),
        )
        .route(
            "/v1/market/{market}/{item}",
            get(market::detail).with_state(markets.clone()),
        )
        .route(
            "/v1/market/{market}/{item}/history",
            get(market::history).with_state(markets),
        );
    // What is of one person is never open, nor kept by anybody on the way.
    let account = guarded(account::router(writer), limit)
        .layer(middleware::map_response(not_kept));
    let rest = Router::new().fallback(not_found);
    guarded(open, limit)
        .layer(cors)
        .merge(account)
        .merge(guarded(rest, limit))
}

async fn not_kept(mut response: Response) -> Response {
    let how = HeaderValue::from_static("no-store");
    response.headers_mut().insert(header::CACHE_CONTROL, how);
    response
}

/// Counts the requests, and does not let them take too long.
fn guarded(router: Router, limit: &Arc<Limit>) -> Router {
    router
        .layer(middleware::from_fn(in_time))
        .layer(middleware::from_fn_with_state(limit.clone(), limited))
}

/// What a browser may do with the pages, and with what they load.
async fn secured(mut response: Response) -> Response {
    let headers = response.headers_mut();
    for (name, value) in [
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'self'; img-src 'self' data:; style-src-attr 'unsafe-inline'; \
             object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
        ),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "same-origin"),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    response
}

/// Why a request has no answer.
enum Refusal {
    Unknown,
    TooMany,
    Unavailable,
}

#[derive(Serialize)]
struct Problem {
    error: &'static str,
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::Unknown => (StatusCode::NOT_FOUND, "Non esiste"),
            Self::TooMany => (
                StatusCode::TOO_MANY_REQUESTS,
                "Troppe richieste: riprova tra un minuto",
            ),
            Self::Unavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                "Il mercato non risponde: riprova tra poco",
            ),
        };
        problem(status, error)
    }
}

/// Every refusal says why in the same way.
fn problem(status: StatusCode, error: &'static str) -> Response {
    (status, Json(Problem { error })).into_response()
}

async fn not_found() -> Refusal {
    Refusal::Unknown
}

async fn limited(State(limit): State<Arc<Limit>>, request: Request, next: Next) -> Response {
    if !limit.allows(origin(request.headers())) {
        return Refusal::TooMany.into_response();
    }
    next.run(request).await
}

/// Only the database can make a request slow.
async fn in_time(request: Request, next: Next) -> Response {
    let is_account = request.uri().path().contains("/v1/account");
    tokio::time::timeout(PATIENCE, next.run(request))
        .await
        .unwrap_or_else(|_| {
            tracing::error!("richiesta oltre il tempo massimo");
            if is_account {
                account::Denied::Unavailable.into_response()
            } else {
                Refusal::Unavailable.into_response()
            }
        })
}
