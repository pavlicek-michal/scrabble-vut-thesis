use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::db::RegisterError;
use crate::game::MoveError;

/// The answer when there is nothing to say. It isn't empty, because Safari sometimes takes an empty
/// answer for a lost connection.
pub type Done = Json<()>;
pub const DONE: Done = Json(());

/// An error sent to the frontend as `{"error": code}`, which translates it for the player.
#[derive(Debug)]
pub enum ApiError {
    BadRequest(&'static str),
    Unauthorized(&'static str),
    NotFound,
    Conflict(&'static str),
    TooManyRequests,
    Move(MoveError),
    Internal(anyhow::Error),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, body) = match self {
            ApiError::BadRequest(code) => (StatusCode::BAD_REQUEST, json!({ "error": code })),
            ApiError::Unauthorized(code) => (StatusCode::UNAUTHORIZED, json!({ "error": code })),
            ApiError::NotFound => (StatusCode::NOT_FOUND, json!({ "error": "not_found" })),
            ApiError::Conflict(code) => (StatusCode::CONFLICT, json!({ "error": code })),
            ApiError::TooManyRequests => (
                StatusCode::TOO_MANY_REQUESTS,
                json!({ "error": "too_many_requests" }),
            ),
            ApiError::Move(error) => (StatusCode::UNPROCESSABLE_ENTITY, move_error(error)),
            ApiError::Internal(error) => {
                tracing::error!("{error:?}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    json!({ "error": "internal" }),
                )
            }
        };
        (status, Json(body)).into_response()
    }
}

fn move_error(error: MoveError) -> serde_json::Value {
    let code = match error {
        MoveError::InvalidWords(words) => {
            return json!({ "error": "invalid_words", "words": words });
        }
        MoveError::GameOver => "game_over",
        MoveError::NotYourTurn => "not_your_turn",
        MoveError::NotOnRack => "not_on_rack",
        MoveError::BadPlacement => "bad_placement",
        MoveError::NotConnected => "not_connected",
        MoveError::TooEarly => "too_early",
        MoveError::NotEnoughInBag => "not_enough_in_bag",
    };
    json!({ "error": code })
}

impl From<MoveError> for ApiError {
    fn from(error: MoveError) -> Self {
        ApiError::Move(error)
    }
}

impl From<RegisterError> for ApiError {
    fn from(error: RegisterError) -> Self {
        ApiError::Conflict(match error {
            RegisterError::EmailTaken => "email_taken",
            RegisterError::NicknameTaken => "nickname_taken",
        })
    }
}

impl From<rusqlite::Error> for ApiError {
    fn from(error: rusqlite::Error) -> Self {
        ApiError::Internal(error.into())
    }
}

impl From<tokio::task::JoinError> for ApiError {
    fn from(error: tokio::task::JoinError) -> Self {
        ApiError::Internal(error.into())
    }
}
