//! Tells people about their games when they don't have them open: a notification at once, and an
//! e-mail if they still haven't played a while later.

use std::env;
use std::time::{Duration, Instant};

use tokio::task::spawn_blocking;

use crate::AppState;
use crate::db::{GameRecord, Reminder};
use crate::game::{MoveKind, Player};
use crate::limits::MAILS;
use crate::mail::Mailer;
use crate::push::{Notification, PushError};

/// How often the games are looked through.
const ROUND: Duration = Duration::from_secs(60);

/// A browser that has the game open confirms a new move at once. If it doesn't in this time, the
/// phone is asleep or without a signal and only seems to be connected.
const CONFIRMATION: Duration = Duration::from_secs(8);

/// The address of the app for links and as a contact.
pub fn public_url() -> String {
    env::var("PUBLIC_URL").unwrap_or_else(|_| "https://slovosled.michal-pavlicek.cz".into())
}

/// Seconds without a move before an e-mail is sent. People who are just playing don't need it.
fn mail_after() -> i64 {
    let set = env::var("MAIL_AFTER_SECONDS").ok();
    set.and_then(|value| value.parse().ok()).unwrap_or(5 * 60)
}

/// What happened last, "SLOVO za 24 b."
fn last_move(record: &GameRecord) -> Option<String> {
    Some(match &record.game.moves.last()?.kind {
        MoveKind::Play(play) => {
            let word: String = play.word.chars().filter(|c| !"()".contains(*c)).collect();
            format!("{} za {} b.", word.to_uppercase(), play.points)
        }
        MoveKind::Exchange { .. } => "výměna písmen".into(),
        MoveKind::Pass => "vynechaný tah".into(),
        MoveKind::Resign => "konec hry".into(),
    })
}

fn nickname(record: &GameRecord, player: Player) -> String {
    let name = record.nicknames[player].as_deref().unwrap_or("Počítač");
    name.chars().filter(|c| !c.is_control()).collect()
}

fn describe(record: &GameRecord, to: Player) -> Notification {
    let opponent = nickname(record, 1 - to);
    let last = last_move(record);
    let (title, body) = if record.game.end.is_some() {
        let [mine, theirs] = [record.game.scores[to], record.game.scores[1 - to]];
        let winner = record.game.end.as_ref().and_then(|end| end.winner);
        let outcome = match winner {
            Some(winner) if winner == to => "Výhra",
            Some(_) => "Prohra",
            None => "Remíza",
        };
        let resigned = matches!(
            record.game.moves.last().map(|last| &last.kind),
            Some(MoveKind::Resign)
        );
        let body = if resigned {
            format!("{opponent} vzdává hru.")
        } else {
            format!("Soupeř: {opponent}")
        };
        (format!("{outcome} {mine} : {theirs}"), body)
    } else if let Some(last) = last {
        ("Jsi na tahu".into(), format!("{opponent}: {last}"))
    } else if record.game.turn() == to {
        (
            "Nová hra".into(),
            format!("Soupeř: {opponent}. Jsi na tahu."),
        )
    } else {
        ("Nová hra".into(), format!("Začíná {opponent}."))
    };
    Notification {
        title,
        body,
        url: format!("/hra/{}", record.game.id),
        tag: record.game.id.clone(),
    }
}

/// Sends a notification to the opponent of the user who has just done something.
pub fn announce(app: &AppState, game_id: &str, by: &str) {
    let (app, game_id, by) = (app.clone(), game_id.to_string(), by.to_string());
    spawn_blocking(move || {
        if let Err(error) = push(&app, &game_id, &by) {
            tracing::error!("notification about {game_id}: {error:?}");
        }
    });
}

fn push(app: &AppState, game_id: &str, by: &str) -> anyhow::Result<()> {
    let Some(record) = app.db.game(game_id)? else {
        return Ok(());
    };
    let Some(from) = record.game.player_of(by) else {
        return Ok(());
    };
    let to = 1 - from;
    let Some(user_id) = &record.game.players[to] else {
        return Ok(()); // the computer
    };
    let moves = record.game.moves.len();
    let since = Instant::now();
    while app.live.is_watching(game_id, user_id) && since.elapsed() < CONFIRMATION {
        if app.live.has_seen(game_id, user_id, moves) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    let message = describe(&record, to);
    for subscription in app.db.subscriptions(user_id)? {
        match app.vapid.send(&subscription, &message) {
            Ok(()) => {}
            Err(PushError::Gone) => app.db.unsubscribe(&subscription.endpoint)?,
            Err(PushError::Failed(error)) => tracing::warn!("a notification failed: {error:?}"),
        }
    }
    Ok(())
}

/// Sends e-mails for as long as the server runs.
pub async fn remind(app: AppState) {
    let round = ROUND.min(Duration::from_secs(mail_after().unsigned_abs().max(1)));
    loop {
        tokio::time::sleep(round).await;
        let app = app.clone();
        match spawn_blocking(move || send_mails(&app)).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => tracing::error!("reminders: {error:?}"),
            Err(error) => tracing::error!("reminders: {error}"),
        }
    }
}

fn send_mails(app: &AppState) -> anyhow::Result<()> {
    let Some(mailer) = Mailer::load() else {
        return Ok(());
    };
    for reminder in app.db.reminders(mail_after())? {
        if app.live.is_watching(&reminder.game_id, &reminder.user_id) {
            continue;
        }
        let Some(record) = app.db.game(&reminder.game_id)? else {
            continue;
        };
        // they may have played in the meantime
        if record.game.end.is_some() || record.game.moves.len() != reminder.moves {
            continue;
        }
        // marked first: rather no e-mail than the same one every minute
        app.db.mark_reminded(&reminder)?;
        if app.limits.check(MAILS, &reminder.email).is_err() {
            continue;
        }
        let (subject, body) = letter(&record, &reminder, &public_url());
        if let Err(error) = mailer.send(&reminder.email, &subject, body) {
            tracing::warn!("an e-mail failed: {error:?}");
        }
    }
    Ok(())
}

fn letter(record: &GameRecord, reminder: &Reminder, url: &str) -> (String, String) {
    let me = record.game.turn();
    let opponent = nickname(record, 1 - me);
    let last = last_move(record).map_or(String::new(), |last| format!("Poslední tah: {last}\n"));
    let [mine, theirs] = [record.game.scores[me], record.game.scores[1 - me]];
    let body = format!(
        "Ahoj,\n\nve hře Slovosled jsi na tahu. Soupeř: {opponent}\n{last}Stav: {mine} : {theirs}\n\n\
         Hrát dál: {url}/hra/{}\n\n\
         Na tah není časový limit.\n\n-- \n\
         Nechceš tyhle e-maily? Vypni je tady: {url}/bez-emailu?kod={}\n",
        record.game.id, reminder.token
    );
    (format!("Jsi na tahu ({opponent})"), body)
}
