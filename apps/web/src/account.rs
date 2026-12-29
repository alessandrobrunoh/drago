//! The account of a player, the same as in the game: register, sign in and see
//! the character. Only here something is written in the database. These
//! addresses answer only to the pages of the site itself.

use std::{sync::Arc, time::Duration};

use axum::{
    Router,
    body::{Body, Bytes, to_bytes},
    extract::{Request, State},
    http::{HeaderMap, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use drago_content::{ItemId, Rune, SpellId, definition::Slot};
use drago_rules::items::{inventory::Item, rarity::Rarity};
use drago_server::{
    accounts::{
        MOST_ACCOUNTS, MOST_LOGINS, NAME_RULE, NOBODY, PASSWORD_RULE, Passwords, TAKEN, WRONG,
        is_name, is_password, origin,
    },
    limits::Limit,
    storage,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Row};

use crate::{market::percent, problem};

/// The `__Host-` prefix makes the browser refuse it from any other site.
const COOKIE: &str = "__Host-drago";
/// As long as the sessions of the database: see the migration.
const DAYS: u64 = 30;
/// Bytes of a request, at most.
const MOST_BODY: usize = 1024;

struct Office {
    pool: PgPool,
    passwords: Passwords,
    logins: Limit,
    accounts: Limit,
}

/// `pool` comes from [`crate::writing_pool`].
pub(crate) fn router(pool: PgPool) -> Router {
    let office = Office {
        pool,
        passwords: Passwords::default(),
        logins: Limit::new(MOST_LOGINS, Duration::from_secs(60)),
        accounts: Limit::new(MOST_ACCOUNTS, Duration::from_secs(3600)),
    };
    Router::new()
        .route("/v1/account", get(show))
        .route("/v1/account/register", post(register))
        .route("/v1/account/login", post(login))
        .route("/v1/account/logout", post(logout))
        .route("/v1/account/logout-all", post(logout_all))
        .route("/v1/account/password", post(change_password))
        .layer(middleware::from_fn(checked))
        .with_state(Arc::new(office))
}

/// Why an account request is refused.
pub(crate) enum Denied {
    Invalid,
    Name,
    Password,
    Wrong,
    SignedOut,
    WrongCurrent,
    Foreign,
    Taken,
    TooLarge,
    NotJson,
    TooMany,
    Unavailable,
}

impl IntoResponse for Denied {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::Invalid => (StatusCode::BAD_REQUEST, "Richiesta non valida"),
            Self::Name => (StatusCode::BAD_REQUEST, NAME_RULE),
            Self::Password => (StatusCode::BAD_REQUEST, PASSWORD_RULE),
            Self::Wrong => (StatusCode::UNAUTHORIZED, WRONG),
            Self::SignedOut => (StatusCode::UNAUTHORIZED, "Accedi per continuare"),
            Self::WrongCurrent => (StatusCode::FORBIDDEN, "La password attuale è sbagliata"),
            Self::Foreign => (
                StatusCode::FORBIDDEN,
                "Richiesta non ammessa da questo indirizzo",
            ),
            Self::Taken => (StatusCode::CONFLICT, TAKEN),
            Self::TooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "Richiesta troppo grande"),
            Self::NotJson => (
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "Serve una richiesta JSON",
            ),
            Self::TooMany => (
                StatusCode::TOO_MANY_REQUESTS,
                "Troppi tentativi: riprova più tardi",
            ),
            Self::Unavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                "L'account non risponde: riprova tra poco",
            ),
        };
        problem(status, error)
    }
}

/// The cause goes only in the log.
fn broken(cause: impl std::fmt::Display) -> Denied {
    tracing::error!("account non riuscito: {cause}");
    Denied::Unavailable
}

/// What every request that changes something must be, before anybody reads it: a
/// small piece of JSON sent by a page of this site. A form of another site can
/// send neither.
async fn checked(request: Request, next: Next) -> Result<Response, Denied> {
    if request.method() != Method::POST {
        return Ok(next.run(request).await);
    }
    if !is_from_here(request.headers()) {
        return Err(Denied::Foreign);
    }
    if !is_json(request.headers()) {
        return Err(Denied::NotJson);
    }
    let (parts, body) = request.into_parts();
    let body = to_bytes(body, MOST_BODY)
        .await
        .map_err(|_| Denied::TooLarge)?;
    Ok(next
        .run(Request::from_parts(parts, Body::from(body)))
        .await)
}

/// Whether `Origin` has the host and port of `Host`. Without one of them it
/// cannot be known, and the answer is no.
fn is_from_here(headers: &HeaderMap) -> bool {
    let text = |name: header::HeaderName| headers.get(name).and_then(|it| it.to_str().ok());
    let from = text(header::ORIGIN).and_then(|address| Some(address.split_once("://")?.1));
    matches!(
        (from, text(header::HOST)),
        (Some(from), Some(host)) if from.eq_ignore_ascii_case(host)
    )
}

fn is_json(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|kind| kind.trim().eq_ignore_ascii_case("application/json"))
}

fn read<T: DeserializeOwned>(body: &Bytes) -> Result<T, Denied> {
    serde_json::from_slice(body).map_err(|_| Denied::Invalid)
}

/// What the database knows of a token.
fn digest(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

/// The token that the browser sent, as the database knows it.
fn session(headers: &HeaderMap) -> Option<Vec<u8>> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .find_map(|pair| {
            let (name, token) = pair.trim().split_once('=')?;
            (name == COOKIE).then(|| digest(token))
        })
}

fn cookie(token: &str, seconds: u64) -> [(header::HeaderName, String); 1] {
    let cookie =
        format!("{COOKIE}={token}; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age={seconds}");
    [(header::SET_COOKIE, cookie)]
}

/// The answer that makes the browser forget its token.
fn signed_out() -> Response {
    (StatusCode::NO_CONTENT, cookie("", 0)).into_response()
}

#[derive(Deserialize)]
struct Credentials {
    name: String,
    password: String,
}

#[derive(Deserialize)]
struct NewPassword {
    current: String,
    new: String,
}

#[derive(Serialize)]
struct Account {
    name: String,
    gold: i64,
    fame: i64,
    /// Missing: full.
    health: Option<f32>,
    worn: Vec<Worn>,
}

#[derive(Serialize)]
struct Worn {
    slot: &'static str,
    item: &'static str,
    spells: Vec<&'static str>,
    rune: Option<&'static str>,
    rune_broken: bool,
    rarity: &'static str,
    durability: i16,
}

async fn show(State(office): State<Arc<Office>>, headers: HeaderMap) -> Result<Response, Denied> {
    let token = session(&headers).ok_or(Denied::SignedOut)?;
    let account = office.account(&token).await?;
    Ok(axum::Json(account).into_response())
}

async fn register(
    State(office): State<Arc<Office>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, Denied> {
    let person: Credentials = read(&body)?;
    if !is_name(&person.name) {
        return Err(Denied::Name);
    }
    if !is_password(&person.password) {
        return Err(Denied::Password);
    }
    if !office.accounts.allows(origin(&headers)) {
        return Err(Denied::TooMany);
    }
    // Before the account is made: without the sessions it could not be used.
    office.forget_expired().await?;
    let fingerprint = office
        .passwords
        .fingerprint(person.password)
        .await
        .map_err(broken)?;
    let character = storage::create_account(&office.pool, &person.name, &fingerprint)
        .await
        .map_err(|problem| match &problem {
            sqlx::Error::Database(cause) if cause.is_unique_violation() => Denied::Taken,
            _ => broken(problem),
        })?;
    office.sign_in(character).await
}

async fn login(
    State(office): State<Arc<Office>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, Denied> {
    if !office.logins.allows(origin(&headers)) {
        return Err(Denied::TooMany);
    }
    let person: Credentials = read(&body)?;
    office.forget_expired().await?;
    let found = storage::find_account(&office.pool, &person.name)
        .await
        .map_err(broken)?;
    let (character, fingerprint) = match found {
        Some((character, fingerprint)) => (Some(character), fingerprint),
        None => (None, NOBODY.to_owned()),
    };
    let is_right = office
        .passwords
        .is_right(person.password, fingerprint)
        .await
        .map_err(broken)?;
    match character.filter(|_| is_right) {
        Some(character) => office.sign_in(character).await,
        None => Err(Denied::Wrong),
    }
}

/// Answers the same when the session is already over.
async fn logout(
    State(office): State<Arc<Office>>,
    headers: HeaderMap,
) -> Result<Response, Denied> {
    if let Some(token) = session(&headers) {
        sqlx::query("DELETE FROM web_sessions WHERE token = $1")
            .bind(token)
            .execute(&office.pool)
            .await
            .map_err(broken)?;
    }
    Ok(signed_out())
}

async fn logout_all(
    State(office): State<Arc<Office>>,
    headers: HeaderMap,
) -> Result<Response, Denied> {
    let token = session(&headers).ok_or(Denied::SignedOut)?;
    let (account, _) = office.owner(&token).await?;
    sqlx::query("DELETE FROM web_sessions WHERE account = $1")
        .bind(account)
        .execute(&office.pool)
        .await
        .map_err(broken)?;
    Ok(signed_out())
}

/// Changes the password and closes the other sessions. It checks a password, so
/// it counts as a login.
async fn change_password(
    State(office): State<Arc<Office>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, Denied> {
    let token = session(&headers).ok_or(Denied::SignedOut)?;
    let (account, old) = office.owner(&token).await?;
    if !office.logins.allows(origin(&headers)) {
        return Err(Denied::TooMany);
    }
    let change: NewPassword = read(&body)?;
    if !is_password(&change.new) {
        return Err(Denied::Password);
    }
    let is_right = office
        .passwords
        .is_right(change.current, old.clone())
        .await
        .map_err(broken)?;
    if !is_right {
        return Err(Denied::WrongCurrent);
    }
    let new = office
        .passwords
        .fingerprint(change.new)
        .await
        .map_err(broken)?;
    office.replace_password(account, &token, &old, &new).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

impl Office {
    /// Old sessions go away when somebody comes in.
    async fn forget_expired(&self) -> Result<(), Denied> {
        sqlx::query("DELETE FROM web_sessions WHERE expires_at <= now()")
            .execute(&self.pool)
            .await
            .map_err(broken)?;
        Ok(())
    }

    /// Opens a session and answers with the account.
    async fn sign_in(&self, character: u64) -> Result<Response, Denied> {
        let mut random = [0; 32];
        getrandom::fill(&mut random).map_err(broken)?;
        let token: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
        let known = digest(&token);
        sqlx::query(
            "INSERT INTO web_sessions (token, account)
             SELECT $1, account FROM characters WHERE id = $2",
        )
        .bind(&known)
        .bind(character as i64)
        .execute(&self.pool)
        .await
        .map_err(broken)?;
        let account = self.account(&known).await?;
        let seconds = DAYS * 24 * 60 * 60;
        Ok((cookie(&token, seconds), axum::Json(account)).into_response())
    }

    /// The account of a session, with the fingerprint of its password. An
    /// expired session is nobody's.
    async fn owner(&self, token: &[u8]) -> Result<(i64, String), Denied> {
        let row = sqlx::query(
            "SELECT accounts.id, accounts.password
             FROM web_sessions JOIN accounts ON accounts.id = web_sessions.account
             WHERE web_sessions.token = $1 AND web_sessions.expires_at > now()",
        )
        .bind(token)
        .fetch_optional(&self.pool)
        .await
        .map_err(broken)?
        .ok_or(Denied::SignedOut)?;
        Ok((
            row.try_get("id").map_err(broken)?,
            row.try_get("password").map_err(broken)?,
        ))
    }

    /// The new password and the end of the other sessions, or neither.
    async fn replace_password(
        &self,
        account: i64,
        token: &[u8],
        old: &str,
        new: &str,
    ) -> Result<(), Denied> {
        let mut change = self.pool.begin().await.map_err(broken)?;
        // Only over the one that was checked: another change can come first.
        let changed =
            sqlx::query("UPDATE accounts SET password = $3 WHERE id = $1 AND password = $2")
                .bind(account)
                .bind(old)
                .bind(new)
                .execute(&mut *change)
                .await
                .map_err(broken)?;
        if changed.rows_affected() == 0 {
            return Err(Denied::WrongCurrent);
        }
        sqlx::query("DELETE FROM web_sessions WHERE account = $1 AND token <> $2")
            .bind(account)
            .bind(token)
            .execute(&mut *change)
            .await
            .map_err(broken)?;
        change.commit().await.map_err(broken)
    }

    /// The character of a session, as it was last saved. It never reads the
    /// password.
    async fn account(&self, token: &[u8]) -> Result<Account, Denied> {
        let row = sqlx::query(
            "SELECT characters.id, characters.name, characters.gold, characters.fame,
                 characters.health
             FROM web_sessions JOIN characters ON characters.account = web_sessions.account
             WHERE web_sessions.token = $1 AND web_sessions.expires_at > now()",
        )
        .bind(token)
        .fetch_optional(&self.pool)
        .await
        .map_err(broken)?
        .ok_or(Denied::SignedOut)?;
        let id: i64 = row.try_get("id").map_err(broken)?;
        Ok(Account {
            name: row.try_get("name").map_err(broken)?,
            gold: row.try_get("gold").map_err(broken)?,
            fame: row.try_get("fame").map_err(broken)?,
            health: row.try_get("health").map_err(broken)?,
            worn: self.worn(id).await.map_err(broken)?,
        })
    }

    /// What a character wears, in the order of the places. What is not in the
    /// game any more is skipped.
    async fn worn(&self, character: i64) -> Result<Vec<Worn>, sqlx::Error> {
        let rows = sqlx::query(
            "SELECT kind, worn, spells, rune, rarity, durability, rune_broken
             FROM items WHERE owner = $1 AND worn IS NOT NULL",
        )
        .bind(character)
        .fetch_all(&self.pool)
        .await?;
        let mut worn = Vec::new();
        for row in &rows {
            let (Some(slot), Some(id)) = (
                Slot::from_key(row.try_get("worn")?),
                ItemId::from_key(row.try_get("kind")?),
            ) else {
                continue;
            };
            // As the game reads it: a group without a choice has its first spell.
            let mut item = Item::new(id);
            let chosen: Vec<String> = row.try_get("spells")?;
            for spell in chosen.iter().filter_map(|key| SpellId::from_key(key)) {
                item.choose(spell);
            }
            let rune = row
                .try_get::<Option<&str>, _>("rune")?
                .and_then(ItemId::from_key)
                .and_then(Rune::from_item)
                .filter(|_| id.is_runic())
                .map(Rune::key);
            let rarity = Rarity::from_key(row.try_get("rarity")?).unwrap_or_default();
            let entry = Worn {
                slot: slot.key(),
                item: id.key(),
                spells: item.spells().map(SpellId::key).collect(),
                rune,
                rune_broken: rune.is_some() && row.try_get("rune_broken")?,
                rarity: rarity.key(),
                durability: percent(row.try_get("durability")?),
            };
            worn.push((slot as u8, entry));
        }
        worn.sort_by_key(|(place, _)| *place);
        Ok(worn.into_iter().map(|(_, entry)| entry).collect())
    }
}
