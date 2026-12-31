//! Accounts. The browser holds a random session token in a cookie, the database only its hash.

use anyhow::Context;
use argon2::Argon2;
use argon2::password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash};
use axum::Json;
use axum::extract::{FromRequestParts, State};
use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{AppendHeaders, IntoResponse};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::task::spawn_blocking;

use crate::AppState;
use crate::db::{Db, User};
use crate::error::ApiError;
use crate::limits::{ACCOUNT_PASSWORDS, Client, NEW_ACCOUNTS, PASSWORDS, RESETS};
use crate::mail::Mailer;
use crate::notify::public_url;

const COOKIE_NAME: &str = "session";
const COOKIE_SECONDS: u32 = 60 * 60 * 24 * 400; // the most that browsers allow

#[derive(Deserialize)]
pub struct Registration {
    nickname: String,
    email: String,
    password: String,
}

#[derive(Deserialize)]
pub struct Credentials {
    email: String,
    password: String,
}

#[derive(Deserialize)]
pub struct Rename {
    nickname: String,
}

#[derive(Deserialize)]
pub struct PasswordChange {
    current: String,
    new: String,
}

pub async fn register(
    State(app): State<AppState>,
    client: Client,
    headers: HeaderMap,
    Json(form): Json<Registration>,
) -> Result<impl IntoResponse, ApiError> {
    app.limits.check(NEW_ACCOUNTS, &client.0)?;
    let nickname = check_nickname(&form.nickname)?;
    let email = form.email.trim();
    if email.len() > 254 || !email.contains('@') || email.contains(char::is_whitespace) {
        return Err(ApiError::BadRequest("bad_email"));
    }
    let hash = hash_password(form.password).await?;
    let guest = guest_of(&app, &headers)?;
    let user = app.db.register(guest.as_ref(), nickname, email, &hash)??;
    sign_in(&app, &headers, user)
}

pub async fn login(
    State(app): State<AppState>,
    client: Client,
    headers: HeaderMap,
    Json(form): Json<Credentials>,
) -> Result<impl IntoResponse, ApiError> {
    let user = check_password(&app, &client, form.email.trim(), form.password).await?;
    if let Some(guest) = guest_of(&app, &headers)? {
        app.db.adopt_games(&guest.id, &user.id)?;
    }
    sign_in(&app, &headers, user)
}

fn sign_in(
    app: &AppState,
    headers: &HeaderMap,
    user: User,
) -> Result<impl IntoResponse + use<>, ApiError> {
    if let Some(old) = session_token(headers) {
        app.db.delete_session(&token_hash(old))?;
    }
    let token = random_token();
    app.db.create_session(&token_hash(&token), &user.id)?;
    Ok((
        [(SET_COOKIE, cookie(headers, &token, COOKIE_SECONDS))],
        Json(user),
    ))
}

/// The guest who sent the request, if it is one.
fn guest_of(app: &AppState, headers: &HeaderMap) -> Result<Option<User>, ApiError> {
    let Some(token) = session_token(headers) else {
        return Ok(None);
    };
    let user = app.db.session_user(&token_hash(token))?;
    Ok(user.filter(User::is_guest))
}

fn check_nickname(nickname: &str) -> Result<&str, ApiError> {
    let nickname = nickname.trim();
    if !(3..=20).contains(&nickname.chars().count()) {
        return Err(ApiError::BadRequest("bad_nickname"));
    }
    Ok(nickname)
}

async fn hash_password(password: String) -> Result<String, ApiError> {
    if password.chars().count() < 6 {
        return Err(ApiError::BadRequest("bad_password"));
    }
    spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|e| ApiError::Internal(anyhow::anyhow!("hashing a password: {e}")))
    })
    .await?
}

async fn check_password(
    app: &AppState,
    client: &Client,
    email: &str,
    password: String,
) -> Result<User, ApiError> {
    app.limits.check(PASSWORDS, &client.0)?;
    app.limits.check(ACCOUNT_PASSWORDS, email)?;
    let wrong = || ApiError::Unauthorized("wrong_credentials");
    let (user, hash) = app.db.user_by_email(email)?.ok_or_else(wrong)?;
    let matches = spawn_blocking(move || {
        PasswordHash::new(&hash).is_ok_and(|hash| {
            Argon2::default()
                .verify_password(password.as_bytes(), &hash)
                .is_ok()
        })
    })
    .await?;
    matches.then_some(user).ok_or_else(wrong)
}

pub async fn rename(
    State(app): State<AppState>,
    user: User,
    Json(form): Json<Rename>,
) -> Result<Json<User>, ApiError> {
    let nickname = check_nickname(&form.nickname)?;
    if !app.db.rename(&user.id, nickname)? {
        return Err(ApiError::Conflict("nickname_taken"));
    }
    Ok(Json(User {
        nickname: nickname.into(),
        ..user
    }))
}

pub async fn change_password(
    State(app): State<AppState>,
    user: User,
    client: Client,
    headers: HeaderMap,
    Json(form): Json<PasswordChange>,
) -> Result<StatusCode, ApiError> {
    let email = user.email.as_deref().ok_or(ApiError::NotFound)?;
    let user = check_password(&app, &client, email, form.current).await?;
    let hash = hash_password(form.new).await?;
    let session = session_token(&headers).map(token_hash).unwrap_or_default();
    app.db.change_password(&user.id, &hash, &session)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
pub struct Recovery {
    available: bool,
}

/// Can people who forgot their password get a new one by e-mail?
pub async fn recovery() -> Json<Recovery> {
    Json(Recovery {
        available: Mailer::load().is_some(),
    })
}

#[derive(Deserialize)]
pub struct Forgotten {
    email: String,
}

/// Sends a link for a new password. The answer is the same whether the account exists or not.
pub async fn forgot_password(
    State(app): State<AppState>,
    client: Client,
    Json(form): Json<Forgotten>,
) -> Result<StatusCode, ApiError> {
    let mailer = Mailer::load().ok_or(ApiError::Conflict("no_mail"))?;
    let email = form.email.trim();
    app.limits.check(PASSWORDS, &client.0)?;
    app.limits.check(RESETS, email)?;
    if let Some((user, _)) = app.db.user_by_email(email)? {
        let token = random_token();
        app.db.create_reset(&token_hash(&token), &user.id)?;
        // the address from the account, not the one that was written now
        let to = user.email.unwrap_or_default();
        let body = format!(
            "Ahoj,\n\nnové heslo do hry Slovosled si nastavíš tady:\n{}/zapomenute-heslo#{token}\n\n\
             Odkaz platí hodinu a jen jednou. Jestli o nové heslo nežádáš, nic nedělej.\n",
            public_url()
        );
        // nobody waits for it, the time would tell that the account exists
        spawn_blocking(move || {
            if let Err(error) = mailer.send(&to, "Nové heslo", body) {
                tracing::warn!("an e-mail failed: {error:?}");
            }
        });
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct Reset {
    token: String,
    new: String,
}

/// Sets a new password by the link from the e-mail and signs in.
pub async fn reset_password(
    State(app): State<AppState>,
    client: Client,
    headers: HeaderMap,
    Json(form): Json<Reset>,
) -> Result<impl IntoResponse, ApiError> {
    app.limits.check(PASSWORDS, &client.0)?;
    // first, so that a password that is too short doesn't use the link up
    let hash = hash_password(form.new).await?;
    let user = app.db.use_reset(&token_hash(&form.token))?;
    let user = user.ok_or(ApiError::Conflict("old_link"))?;
    app.db.change_password(&user.id, &hash, &[])?;
    sign_in(&app, &headers, user)
}

/// For the owner of the server: gives somebody a new password.
pub async fn print_new_password(db: &Db, email: &str) -> anyhow::Result<()> {
    let (user, _) = db.user_by_email(email)?.context("no such account")?;
    let password = random_token()[..10].to_string();
    let hash = hash_password(password.clone()).await;
    let hash = hash.map_err(|error| anyhow::anyhow!("{error:?}"))?;
    db.change_password(&user.id, &hash, &[])?;
    println!("New password: {password}");
    Ok(())
}

pub async fn logout(
    State(app): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    if let Some(token) = session_token(&headers) {
        app.db.delete_session(&token_hash(token))?;
    }
    Ok((
        StatusCode::NO_CONTENT,
        [(SET_COOKIE, cookie(&headers, "", 0))],
    ))
}

/// The signed in user. Whoever keeps coming back stays signed in.
pub async fn me(
    State(app): State<AppState>,
    Visitor(user): Visitor,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    let user = user.ok_or(ApiError::Unauthorized("signed_out"))?;
    let token = session_token(&headers).unwrap_or_default();
    let renewed = app.db.renew_session(&token_hash(token))?;
    let cookie = renewed.then(|| cookie(&headers, token, COOKIE_SECONDS));
    Ok((
        AppendHeaders(cookie.map(|cookie| (SET_COOKIE, cookie))),
        Json(user),
    ))
}

/// Handlers with a `User` argument are available only to people with an account.
impl FromRequestParts<AppState> for User {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &AppState) -> Result<Self, ApiError> {
        match Visitor::from_request_parts(parts, app).await?.0 {
            Some(user) if user.is_guest() => Err(ApiError::Unauthorized("no_account")),
            Some(user) => Ok(user),
            None => Err(ApiError::Unauthorized("signed_out")),
        }
    }
}

/// Whoever sent the request, signed in or not. Guests are from the time when it was possible to
/// play without an account. They get their games back when they register.
pub struct Visitor(pub Option<User>);

impl FromRequestParts<AppState> for Visitor {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &AppState) -> Result<Self, ApiError> {
        Ok(Visitor(match session_token(&parts.headers) {
            Some(token) => app.db.session_user(&token_hash(token))?,
            None => None,
        }))
    }
}

pub fn random_token() -> String {
    rand::random::<[u8; 32]>()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token).to_vec()
}

fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|header| header.to_str().ok())
        .flat_map(|header| header.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE_NAME)
        .map(|(_, value)| value)
}

fn cookie(request: &HeaderMap, value: &str, max_age: u32) -> String {
    // the reverse proxy in front of the server says whether the visitor uses https
    let https = request
        .get("x-forwarded-proto")
        .is_some_and(|proto| proto == "https");
    let secure = if https { "; Secure" } else { "" };
    format!("{COOKIE_NAME}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}")
}
