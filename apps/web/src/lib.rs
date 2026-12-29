//! The public API of the site. It is a program apart from the game: it reads
//! the catalogs that it was built with, and the database of the game without
//! ever writing to it. Its addresses are in `docs/designs/api.md`.

mod market;
mod wiki;

use std::{str::FromStr, sync::Arc, time::Duration};

use axum::{
    Json, Router,
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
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
/// Shorter than [`PATIENCE`], so that who asks learns why.
const ACQUIRE: Duration = Duration::from_secs(2);
/// Longest time for a request.
const PATIENCE: Duration = Duration::from_secs(5);
/// Requests from the same address in a minute.
const MOST_REQUESTS: u32 = 120;

/// A pool that connects only when somebody asks: the wiki works without the
/// database. It cannot write to it.
pub fn pool(url: &str) -> Result<PgPool, sqlx::Error> {
    let options = PgConnectOptions::from_str(url)?.options([
        ("default_transaction_read_only", "on"),
        // A query that nobody waits for any more must not go on.
        ("statement_timeout", "5s"),
    ]);
    Ok(PgPoolOptions::new()
        .max_connections(CONNECTIONS)
        .acquire_timeout(ACQUIRE)
        .connect_lazy_with(options))
}

/// Every address of the API. `pool` comes from [`pool()`].
pub fn router(pool: PgPool) -> Router {
    let wiki = Arc::new(wiki::Page::new());
    let markets = Arc::new(market::Markets::new(pool));
    // Only what everybody can read is open to other sites.
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET]);
    let limit = Arc::new(Limit::new(MOST_REQUESTS, Duration::from_secs(60)));
    Router::new()
        .route("/api/v1/wiki", get(wiki::serve).with_state(wiki))
        .route(
            "/api/v1/market/{market}",
            get(market::overview).with_state(markets.clone()),
        )
        .route(
            "/api/v1/market/{market}/{item}",
            get(market::detail).with_state(markets),
        )
        .fallback(not_found)
        // The last layer is the first to see a request.
        .layer(middleware::from_fn(in_time))
        .layer(middleware::from_fn_with_state(limit, limited))
        .layer(CompressionLayer::new())
        .layer(cors)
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
        (status, Json(Problem { error })).into_response()
    }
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
    tokio::time::timeout(PATIENCE, next.run(request))
        .await
        .unwrap_or_else(|_| {
            tracing::error!("richiesta oltre il tempo massimo");
            Refusal::Unavailable.into_response()
        })
}
