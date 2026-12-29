//! Registration and login over HTTP. The answer is a ticket for the door.
//!
//! This service does not encrypt: only programs on the same computer can reach
//! it. On a public server one of them is Traefik, which answers in HTTPS and
//! says where each request comes from. See `deploy`.

use std::{
    net::{IpAddr, Ipv4Addr},
    sync::Arc,
    time::Duration,
};

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use axum::{
    Form, Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};
use bevy::log::error;
use serde::Deserialize;
use sqlx::PgPool;
use tokio::sync::{Semaphore, mpsc::UnboundedSender, oneshot};

use crate::{Ticket, limits::Limit, records::News, storage};

/// Longest wait for the game world to prepare a character.
const PATIENCE: Duration = Duration::from_secs(10);
/// Passwords checked at the same time: each one is slow and heavy on purpose.
const CHECKS: usize = 2;
/// Logins from the same address in a minute.
const MOST_LOGINS: u32 = 10;
/// New accounts from the same address in an hour. Friends can share a house.
const MOST_ACCOUNTS: u32 = 10;

#[derive(Clone)]
struct Office {
    pool: PgPool,
    news: UnboundedSender<News>,
    checks: Arc<Semaphore>,
    logins: Arc<Limit>,
    accounts: Arc<Limit>,
}

#[derive(Deserialize)]
struct Credentials {
    name: String,
    password: String,
}

enum Refusal {
    Name,
    Password,
    Taken,
    Wrong,
    TooMany,
    Broken,
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        let (status, text) = match self {
            Self::Name => (
                StatusCode::BAD_REQUEST,
                "Il nome deve avere da 3 a 16 lettere o cifre",
            ),
            Self::Password => (
                StatusCode::BAD_REQUEST,
                "La password deve avere almeno 8 caratteri",
            ),
            Self::Taken => (StatusCode::CONFLICT, "Questo nome è già preso"),
            Self::Wrong => (StatusCode::UNAUTHORIZED, "Nome o password sbagliati"),
            Self::TooMany => (
                StatusCode::TOO_MANY_REQUESTS,
                "Troppi tentativi: riprova più tardi",
            ),
            Self::Broken => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Il server ha un problema: riprova tra poco",
            ),
        };
        (status, text).into_response()
    }
}

/// The person must not see the details, but who runs the server must.
fn broken(problem: impl std::fmt::Display) -> Refusal {
    error!("accesso non riuscito: {problem}");
    Refusal::Broken
}

pub fn router(pool: PgPool, news: UnboundedSender<News>) -> Router {
    Router::new()
        .route("/login", post(login))
        .route("/api/v1/combat-history", post(history))
        .route("/register", post(register))
        .layer(DefaultBodyLimit::max(1024))
        .with_state(Office {
            pool,
            news,
            checks: Arc::new(Semaphore::new(CHECKS)),
            logins: Arc::new(Limit::new(MOST_LOGINS, Duration::from_secs(60))),
            accounts: Arc::new(Limit::new(MOST_ACCOUNTS, Duration::from_secs(3600))),
        })
}

/// Where a request comes from. The last address is the one written by Traefik:
/// the others could be invented. Without any, it comes from this computer.
fn origin(headers: &HeaderMap) -> IpAddr {
    headers
        .get_all("x-forwarded-for")
        .iter()
        .next_back()
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.rsplit(',').next()?.trim().parse().ok())
        .unwrap_or(Ipv4Addr::LOCALHOST.into())
}

async fn login(
    State(office): State<Office>,
    headers: HeaderMap,
    Form(person): Form<Credentials>,
) -> Result<Vec<u8>, Refusal> {
    let character = authenticate(&office, &headers, person).await?;
    office.ticket(character).await
}

async fn history(
    State(office): State<Office>,
    headers: HeaderMap,
    Form(person): Form<Credentials>,
) -> Result<Json<drago_rules::combat::history::History>, Refusal> {
    let character = authenticate(&office, &headers, person).await?;
    storage::combat_history(&office.pool, character).await.map(Json).map_err(broken)
}

async fn authenticate(office: &Office, headers: &HeaderMap, person: Credentials) -> Result<u64, Refusal> {
    if !office.logins.allows(origin(headers)) {
        return Err(Refusal::TooMany);
    }
    let (character, fingerprint) = storage::find_account(&office.pool, &person.name)
        .await
        .map_err(broken)?
        .ok_or(Refusal::Wrong)?;
    let is_right = office
        .slowly(move || {
            let fingerprint = PasswordHash::new(&fingerprint)?;
            match Argon2::default().verify_password(person.password.as_bytes(), &fingerprint) {
                Err(argon2::password_hash::Error::PasswordInvalid) => Ok(false),
                result => result.map(|()| true),
            }
        })
        .await?;
    if !is_right {
        return Err(Refusal::Wrong);
    }
    Ok(character)
}

async fn register(
    State(office): State<Office>,
    headers: HeaderMap,
    Form(person): Form<Credentials>,
) -> Result<Vec<u8>, Refusal> {
    let is_simple = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    if !(3..=16).contains(&person.name.len()) || !person.name.chars().all(is_simple) {
        return Err(Refusal::Name);
    }
    if person.password.chars().count() < 8 {
        return Err(Refusal::Password);
    }
    if !office.accounts.allows(origin(&headers)) {
        return Err(Refusal::TooMany);
    }
    let fingerprint = office
        .slowly(move || {
            let fingerprint = Argon2::default().hash_password(person.password.as_bytes())?;
            Ok(fingerprint.to_string())
        })
        .await?;
    let character = storage::create_account(&office.pool, &person.name, &fingerprint)
        .await
        .map_err(|problem| match &problem {
            sqlx::Error::Database(cause) if cause.is_unique_violation() => Refusal::Taken,
            _ => broken(problem),
        })?;
    office.ticket(character).await
}

impl Office {
    /// Password work, away from the threads that answer everybody else.
    async fn slowly<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> argon2::password_hash::Result<T> + Send + 'static,
    ) -> Result<T, Refusal> {
        let _permit = self.checks.acquire().await.map_err(broken)?;
        tokio::task::spawn_blocking(work)
            .await
            .map_err(broken)?
            .map_err(broken)
    }

    /// Asks the game world to prepare the character.
    async fn ticket(&self, character: u64) -> Result<Vec<u8>, Refusal> {
        let (reply, answer) = oneshot::channel::<Ticket>();
        self.news
            .send(News::Knock {
                id: character,
                reply,
            })
            .map_err(broken)?;
        let ticket = tokio::time::timeout(PATIENCE, answer)
            .await
            .map_err(broken)?
            .map_err(broken)?;
        let mut bytes = Vec::new();
        ticket.write(&mut bytes).map_err(broken)?;
        Ok(bytes)
    }
}
