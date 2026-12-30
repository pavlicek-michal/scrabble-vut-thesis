//! Tickets for live connections. Some hostings of the frontend don't forward WebSockets, so the
//! browser opens them straight to this server. It doesn't send the cookie there, but a ticket.

use std::collections::HashMap;
use std::env;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::{FromRequestParts, Query, State};
use axum::http::request::Parts;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::auth::random_token;
use crate::db::User;
use crate::error::ApiError;

const VALID: Duration = Duration::from_secs(30);

/// Users by their unused tickets. Each ticket opens one connection.
#[derive(Default)]
pub struct Tickets(Mutex<HashMap<String, (User, Instant)>>);

impl Tickets {
    fn issue(&self, user: User, now: Instant) -> String {
        let mut tickets = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        tickets.retain(|_, (_, end)| *end > now);
        let ticket = random_token();
        tickets.insert(ticket.clone(), (user, now + VALID));
        ticket
    }

    fn redeem(&self, ticket: &str, now: Instant) -> Option<User> {
        let mut tickets = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let (user, end) = tickets.remove(ticket)?;
        (end > now).then_some(user)
    }
}

#[derive(Serialize)]
pub struct Ticket {
    ticket: String,
    /// Where to connect, null for the address of the page.
    address: Option<String>,
}

pub async fn issue(State(app): State<AppState>, user: User) -> Json<Ticket> {
    Json(Ticket {
        ticket: app.tickets.issue(user, Instant::now()),
        address: env::var("LIVE_ADDRESS").ok(),
    })
}

/// The user who opens a live connection.
pub struct Holder(pub User);

#[derive(Deserialize)]
struct Shown {
    #[serde(default)]
    ticket: String,
}

impl FromRequestParts<AppState> for Holder {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &AppState) -> Result<Self, ApiError> {
        Query::<Shown>::try_from_uri(&parts.uri)
            .ok()
            .and_then(|shown| app.tickets.redeem(&shown.ticket, Instant::now()))
            .map(Holder)
            .ok_or(ApiError::Unauthorized("signed_out"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ticket_works_once_and_not_for_long() {
        let user = || User {
            id: "a".into(),
            nickname: "a".into(),
            email: None,
        };
        let tickets = Tickets::default();
        let now = Instant::now();
        let ticket = tickets.issue(user(), now);
        assert!(tickets.redeem("", now).is_none());
        assert!(tickets.redeem(&ticket, now).is_some());
        assert!(tickets.redeem(&ticket, now).is_none());
        let old = tickets.issue(user(), now);
        assert!(tickets.redeem(&old, now + VALID).is_none());
    }
}
