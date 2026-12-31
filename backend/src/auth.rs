//! Accounts. The browser holds a random session token in a cookie, the database only its hash.

use argon2::Argon2;
use argon2::password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash};
use axum::Json;
use axum::extract::{FromRequestParts, State};
use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{AppendHeaders, IntoResponse};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::task::spawn_blocking;

use crate::AppState;
use crate::db::User;
use crate::error::ApiError;
use crate::limits::{ACCOUNT_PASSWORDS, Client, NEW_ACCOUNTS, PASSWORDS};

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

/// Lets a visitor play without registration.
pub async fn guest(
    State(app): State<AppState>,
    client: Client,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    app.limits.check(NEW_ACCOUNTS, &client.0)?;
    let user = app.db.create_guest()?;
    sign_in(&app, &headers, user)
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
    user: User,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    let token = session_token(&headers).unwrap_or_default();
    let renewed = app.db.renew_session(&token_hash(token))?;
    let cookie = renewed.then(|| cookie(&headers, token, COOKIE_SECONDS));
    Ok((
        AppendHeaders(cookie.map(|cookie| (SET_COOKIE, cookie))),
        Json(user),
    ))
}

/// Handlers with a `User` argument are available only to signed in users.
impl FromRequestParts<AppState> for User {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &AppState) -> Result<Self, ApiError> {
        let signed_out = || ApiError::Unauthorized("signed_out");
        let token = session_token(&parts.headers).ok_or_else(signed_out)?;
        app.db
            .session_user(&token_hash(token))?
            .ok_or_else(signed_out)
    }
}

/// Whoever sent the request, signed in or not.
pub struct Visitor(pub Option<User>);

impl FromRequestParts<AppState> for Visitor {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &AppState) -> Result<Self, ApiError> {
        match User::from_request_parts(parts, app).await {
            Ok(user) => Ok(Visitor(Some(user))),
            Err(ApiError::Unauthorized(_)) => Ok(Visitor(None)),
            Err(error) => Err(error),
        }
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
