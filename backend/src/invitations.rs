//! Games with friends. They have no time limit, so an invitation waits in the database until
//! somebody accepts it, and its link then leads both players to the game.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;
use serde::Serialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::auth::Visitor;
use crate::db::{Invitation, User};
use crate::error::ApiError;
use crate::games::GameId;
use crate::notify;

#[derive(Serialize)]
pub struct Code {
    code: String,
}

/// The same invitation is returned until somebody accepts it.
pub async fn create(State(app): State<AppState>, user: User) -> Result<Json<Code>, ApiError> {
    let code = app.db.invite(&user.id)?;
    Ok(Json(Code { code }))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvitationView {
    from: String,
    mine: bool,
    /// Somebody has already accepted it.
    accepted: bool,
    /// Only for the two players.
    game_id: Option<String>,
}

pub async fn get(
    State(app): State<AppState>,
    Visitor(user): Visitor,
    Path(code): Path<String>,
) -> Result<Json<InvitationView>, ApiError> {
    let Invitation {
        from,
        nickname,
        game,
    } = app.db.invitation(&code)?.ok_or(ApiError::NotFound)?;
    let is_me = |id: &str| user.as_ref().is_some_and(|user| user.id == id);
    Ok(Json(InvitationView {
        from: nickname,
        mine: is_me(&from),
        accepted: game.is_some(),
        game_id: game
            .filter(|game| game.players.iter().any(|id| is_me(id)))
            .map(|game| game.id),
    }))
}

/// Starts the game. Those who already play it just get back to it.
pub async fn accept(
    State(app): State<AppState>,
    user: User,
    Path(code): Path<String>,
) -> Result<Json<GameId>, ApiError> {
    let accepted = app.db.accept_invitation(&code, &user.id)?;
    let (game_id, new) = accepted
        .ok_or(ApiError::NotFound)?
        .map_err(ApiError::Conflict)?;
    if new {
        notify::announce(&app, &game_id, &user.id);
    }
    Ok(Json(GameId { game_id }))
}

/// Describes the app for its installation from an invitation. An iPhone doesn't share anything
/// between the browser and the installed app, so the app has to find the invitation by itself.
pub async fn manifest(Path(code): Path<String>) -> Result<impl IntoResponse, ApiError> {
    manifest_for("pozvanka", &code)
}

/// `page` is where the code belongs, see `installedFrom` in the frontend.
pub fn manifest_for(page: &str, code: &str) -> Result<impl IntoResponse + use<>, ApiError> {
    if code.len() > 40 || !code.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(ApiError::NotFound);
    }
    let mut manifest: Value =
        serde_json::from_str(include_str!("../../frontend/static/manifest.webmanifest"))
            .map_err(|e| ApiError::Internal(e.into()))?;
    manifest["start_url"] = json!(format!("/?{page}={code}"));
    let kind = [(CONTENT_TYPE, "application/manifest+json")];
    Ok((kind, manifest.to_string()))
}
