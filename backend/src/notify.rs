//! Tells people about their games when they don't have them open: a notification at once, and an
//! e-mail if they still haven't played a while later.

use std::env;
use std::time::{Duration, Instant};

use tokio::task::spawn_blocking;

use crate::AppState;
use crate::db::{GameRecord, Reminder};
use crate::game::{EndReason, MoveKind, Player};
use crate::limits::MAILS;
use crate::mail::Mailer;
use crate::push::{Notification, PushError};

/// How often the games are looked through.
const ROUND: Duration = Duration::from_secs(60);

/// A browser that has the game open confirms a new move at once. If it doesn't in this time, the
/// phone is asleep or without a signal and only seems to be connected.
const CONFIRMATION: Duration = Duration::from_secs(8);
/// Seconds that belong to the first attempt to deliver a notification.
const FIRST_ATTEMPT: i64 = 45;
/// Seconds without a move of a friend before one reminder.
const LONG_WAIT: i64 = 2 * 24 * 60 * 60;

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
        let abandoned = matches!(&record.game.end, Some(end) if end.reason == EndReason::Abandoned);
        let resigned = matches!(
            record.game.moves.last().map(|last| &last.kind),
            Some(MoveKind::Resign)
        );
        let body = if resigned {
            format!("{opponent} vzdává hru.")
        } else if abandoned {
            format!("Dlouho nepřišel tah. Soupeř: {opponent}")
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
        waiting: 0,
    }
}

/// Sends a notification to the opponent of the user who has just done something.
pub fn announce(app: &AppState, game_id: &str, by: &str) {
    let (app, game_id, by) = (app.clone(), game_id.to_string(), by.to_string());
    spawn_blocking(move || {
        if let Err(error) = tell_opponent(&app, &game_id, &by) {
            tracing::error!("notification about {game_id}: {error:?}");
        }
    });
}

fn tell_opponent(app: &AppState, game_id: &str, by: &str) -> anyhow::Result<()> {
    let Some(record) = app.db.game(game_id)? else {
        return Ok(());
    };
    let Some(from) = record.game.player_of(by) else {
        return Ok(());
    };
    // there is nobody to tell when the opponent is the computer
    if let Some(user_id) = &record.game.players[1 - from] {
        // saved first, so that a restart or a lost connection only delays it
        app.db.must_tell(game_id, user_id)?;
        tell(app, &record, user_id)?;
    }
    Ok(())
}

/// Tells the user what happened in the game, unless they are looking at it.
fn tell(app: &AppState, record: &GameRecord, user_id: &str) -> anyhow::Result<()> {
    let game_id = &record.game.id;
    let Some(player) = record.game.player_of(user_id) else {
        return Ok(());
    };
    let moves = record.game.moves.len();
    let since = Instant::now();
    while app.live.is_watching(game_id, user_id) && since.elapsed() < CONFIRMATION {
        if app.live.has_seen(game_id, user_id, moves) {
            return Ok(app.db.told(game_id, user_id, true)?);
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    let delivered = send(app, user_id, describe(record, player))?;
    Ok(app.db.told(game_id, user_id, delivered)?)
}

/// Returns false if it makes sense to try it again later.
fn send(app: &AppState, user_id: &str, mut message: Notification) -> anyhow::Result<bool> {
    message.waiting = app.db.waiting_for(user_id)?;
    let (mut delivered, mut failed) = (false, false);
    for subscription in app.db.subscriptions(user_id)? {
        match app.vapid.send(&subscription, &message) {
            Ok(()) => delivered = true,
            Err(PushError::Gone) => app.db.unsubscribe(&subscription.endpoint)?,
            Err(PushError::Failed(error)) => {
                failed = true;
                tracing::warn!("a notification failed: {error:?}");
            }
        }
    }
    Ok(delivered || !failed)
}

/// Notifications that couldn't be delivered.
fn send_lost(app: &AppState) -> anyhow::Result<()> {
    for (game_id, user_id) in app.db.untold(FIRST_ATTEMPT)? {
        if let Some(record) = app.db.game(&game_id)? {
            tell(app, &record, &user_id)?;
        }
    }
    Ok(())
}

/// Reminds friends of a game that has been waiting for them for a long time.
fn nudge(app: &AppState) -> anyhow::Result<()> {
    for (game_id, user_id) in app.db.nudges(LONG_WAIT)? {
        let Some(record) = app.db.game(&game_id)? else {
            continue;
        };
        let me = record.game.turn();
        if record.game.end.is_some() || record.game.players[me].as_ref() != Some(&user_id) {
            continue; // they have just played
        }
        let opponent = nickname(&record, 1 - me);
        let message = Notification {
            body: format!("{opponent} čeká na tvůj tah."),
            ..describe(&record, me)
        };
        send(app, &user_id, message)?;
    }
    Ok(())
}

/// Sends reminders and what couldn't be delivered, for as long as the server runs.
pub async fn remind(app: AppState) {
    let round = ROUND.min(Duration::from_secs(mail_after().unsigned_abs().max(1)));
    loop {
        tokio::time::sleep(round).await;
        let app = app.clone();
        match spawn_blocking(move || {
            for task in [send_lost, nudge, send_mails] {
                if let Err(error) = task(&app) {
                    tracing::error!("reminders: {error:?}");
                }
            }
        })
        .await
        {
            Ok(()) => {}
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
