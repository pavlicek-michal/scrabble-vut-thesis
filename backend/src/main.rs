//! Server of Slovosled: accounts, games, the computer opponent and the built frontend.

mod auth;
mod backup;
mod db;
mod error;
mod game;
mod games;
mod invitations;
mod leagues;
mod limits;
mod mail;
mod notify;
mod push;
mod tickets;
mod view;

use std::env;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Context;
use axum::Router;
use axum::extract::Request;
use axum::http::HeaderValue;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{get, post};
use mentat::engine::Engine;
use tower_http::services::{ServeDir, ServeFile};

use crate::db::Db;
use crate::error::ApiError;
use crate::games::Live;
use crate::limits::Limits;
use crate::push::Vapid;
use crate::tickets::Tickets;

#[derive(Clone)]
pub struct AppState {
    db: Arc<Db>,
    engine: Arc<Engine>,
    live: Arc<Live>,
    limits: Arc<Limits>,
    tickets: Arc<Tickets>,
    vapid: Arc<Vapid>,
}

/// Paths are relative to the root of the repository, where the server is started.
fn path(variable: &str, default: &str) -> PathBuf {
    env::var_os(variable).map_or_else(|| default.into(), PathBuf::from)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let database = path("DATABASE", "slovosled.db");
    let db = Db::open(&database).with_context(|| format!("opening {}", database.display()))?;

    let arguments: Vec<String> = env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => {}
        ["new-password", email] => return auth::print_new_password(&db, email).await,
        _ => anyhow::bail!("usage: slovosled [new-password <e-mail>]"),
    }

    let dictionary = path("DICTIONARY", "dictionary/combined.dic");
    tracing::info!("loading {}", dictionary.display());
    let engine =
        Engine::load(&dictionary).with_context(|| format!("loading {}", dictionary.display()))?;

    let vapid = Vapid::new(
        &db.secret("vapid", Vapid::random_key)?,
        notify::public_url(),
    )?;
    let state = AppState {
        db: Arc::new(db),
        engine: Arc::new(engine),
        live: Arc::new(Live::new()),
        limits: Arc::default(),
        tickets: Arc::default(),
        vapid: Arc::new(vapid),
    };
    tokio::spawn(notify::remind(state.clone()));
    if let Some(folder) = env::var_os("BACKUPS") {
        tokio::spawn(backup::keep(state.db.clone(), folder.into()));
    }
    let app = router(state);
    let address = env::var("ADDRESS").unwrap_or_else(|_| "127.0.0.1:8000".into());
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .with_context(|| format!("listening on {address}"))?;
    tracing::info!("listening on http://{address}");
    let app = app.into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, app).await?;
    Ok(())
}

fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/register", post(auth::register))
        .route("/login", post(auth::login))
        .route("/logout", post(auth::logout))
        .route("/me", get(auth::me).patch(auth::rename))
        .route("/me/password", post(auth::change_password))
        .route("/password", get(auth::recovery))
        .route("/password/forgot", post(auth::forgot_password))
        .route("/password/reset", post(auth::reset_password))
        .route("/games", get(games::list).post(games::create))
        .route("/games/{id}", get(games::get))
        .route("/waiting", get(games::waiting))
        .route("/games/{id}/moves", post(games::make_move))
        .route("/games/{id}/hint", get(games::hint))
        .route("/games/{id}/rematch", post(games::rematch))
        .route("/me/mail", get(mail::settings).post(mail::change))
        .route("/mail/stop", post(mail::unsubscribe))
        .route("/push", get(push::key).post(push::subscribe))
        .route("/push/stop", post(push::unsubscribe))
        .route("/manifest/{code}", get(invitations::manifest))
        .route("/manifest/liga/{code}", get(leagues::manifest))
        .route("/invitations", post(invitations::create))
        .route(
            "/invitations/{code}",
            get(invitations::get).post(invitations::accept),
        )
        .route("/leagues", get(leagues::list).post(leagues::create))
        .route("/leagues/{id}", get(leagues::get))
        .route("/leagues/{id}/join", post(leagues::join))
        .route("/leagues/{id}/leave", post(leagues::leave))
        .route("/games/{id}/claim", post(games::claim))
        .route(
            "/games/{id}/analysis",
            get(games::saved_analyses).post(games::analyse),
        )
        .route("/games/{id}/live", get(games::live))
        .route("/words", post(games::unknown_words))
        .route("/ticket", post(tickets::issue))
        .route("/matchmaking", get(games::matchmaking))
        .fallback(async || ApiError::NotFound)
        .with_state(state);

    // the frontend decides what to show for paths that aren't files
    let frontend = path("FRONTEND", "frontend/build");
    let index = ServeFile::new(frontend.join("index.html"));
    Router::new()
        .nest("/api", api)
        .fallback_service(
            ServeDir::new(frontend)
                .precompressed_br()
                .precompressed_gzip()
                .fallback(index.precompressed_br().precompressed_gzip()),
        )
        .layer(middleware::from_fn(cache))
}

/// Built files have a hash in the name, so browsers can keep them forever. They ask about the rest.
async fn cache(request: Request, next: Next) -> Response {
    let path = request.uri().path();
    let (built, api) = (
        path.starts_with("/_app/immutable/"),
        path.starts_with("/api/"),
    );
    let mut response = next.run(request).await;
    let value = if api {
        "no-store"
    } else if built
        && response
            .headers()
            .get(CONTENT_TYPE)
            .is_some_and(|kind| kind != "text/html")
    {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let value = HeaderValue::from_static(value);
    response.headers_mut().insert(CACHE_CONTROL, value);
    response
}
