//! E-mails for players who are on turn and don't have the game open.

use std::env;
use std::path::Path;
use std::time::Duration;

use anyhow::Context;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use lettre::message::Mailbox;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Address, Message, SmtpTransport, Transport};
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::db::User;
use crate::error::ApiError;

const TIMEOUT: Duration = Duration::from_secs(20);

/// Access to a mailbox, from a file with lines like `HOST=smtp.example.com`.
pub struct Mailer {
    host: String,
    user: String,
    password: String,
}

impl Mailer {
    /// Reads the file named by `MAIL_CONFIG`. `None` if it isn't there or isn't filled in, then the
    /// game works without e-mails. It is read for every use, so a change needs no restart.
    pub fn load() -> Option<Self> {
        let file = env::var_os("MAIL_CONFIG")?;
        Self::parse(&std::fs::read_to_string(Path::new(&file)).ok()?)
    }

    fn parse(text: &str) -> Option<Self> {
        let value = |name: &str| {
            let mut lines = text.lines().filter(|line| !line.starts_with('#'));
            let value = lines.find_map(|line| line.strip_prefix(name)?.strip_prefix('='))?;
            let value = value.trim();
            (!value.is_empty()).then(|| value.to_string())
        };
        Some(Mailer {
            host: value("HOST")?,
            user: value("USER")?,
            password: value("PASSWORD")?,
        })
    }

    /// Blocks until the message is handed over.
    pub fn send(&self, to: &str, subject: &str, body: String) -> anyhow::Result<()> {
        let from: Address = self.user.parse().context("the sender")?;
        let message = Message::builder()
            .from(Mailbox::new(Some("Slovosled".into()), from))
            .to(Mailbox::new(None, to.parse().context("the recipient")?))
            .subject(subject)
            .body(body)?;
        let credentials = Credentials::new(self.user.clone(), self.password.clone());
        SmtpTransport::relay(&self.host)?
            .credentials(credentials)
            .timeout(Some(TIMEOUT))
            .build()
            .send(&message)?;
        Ok(())
    }
}

#[derive(Serialize)]
pub struct MailSettings {
    /// Can the server send e-mails at all?
    available: bool,
    enabled: bool,
}

pub async fn settings(
    State(app): State<AppState>,
    user: User,
) -> Result<Json<MailSettings>, ApiError> {
    Ok(Json(MailSettings {
        available: Mailer::load().is_some(),
        enabled: app.db.wants_mail(&user.id)?,
    }))
}

#[derive(Deserialize)]
pub struct Change {
    enabled: bool,
}

pub async fn change(
    State(app): State<AppState>,
    user: User,
    Json(Change { enabled }): Json<Change>,
) -> Result<StatusCode, ApiError> {
    app.db.set_mail(&user.id, enabled)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct Leaving {
    token: String,
}

/// Turns the e-mails off from a link in one of them, without signing in.
pub async fn unsubscribe(
    State(app): State<AppState>,
    Json(Leaving { token }): Json<Leaving>,
) -> Result<StatusCode, ApiError> {
    if !app.db.stop_mail(&token)? {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unfinished_file_turns_mail_off() {
        let full = "# comment\nHOST=smtp.example.com\nUSER=a@example.com\nPASSWORD= p=q \n";
        let mailer = Mailer::parse(full).unwrap();
        assert_eq!(
            (&*mailer.host, &*mailer.password),
            ("smtp.example.com", "p=q")
        );
        assert!(Mailer::parse("HOST=a\nUSER=b\nPASSWORD=\n").is_none());
        assert!(Mailer::parse("").is_none());
    }
}
