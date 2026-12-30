//! Playing: starting games, moves, the computer opponent, live updates and analysis.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::Json;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::response::Response;
use mentat::engine::{Engine, Strategy};
use serde::{Deserialize, Serialize};
use tokio::sync::{Semaphore, broadcast, oneshot};
use tokio::task::spawn_blocking;

use crate::AppState;
use crate::db::{GameRecord, User, new_id};
use crate::error::ApiError;
use crate::game::{Action, Game, PlacedTile, Player, evaluate, tiles_of};
use crate::view::GameView;

/// The computer checks its moves in order until one is legal.
const COMPUTER_CANDIDATES: usize = 20;
const ANALYSIS_MOVES: usize = 100;
/// Positions computed at the same time; each one keeps a CPU core busy.
const MAX_SEARCHES: usize = 2;

/// State that doesn't need to survive a restart.
pub struct Live {
    /// Signals a change of the game to everybody who watches it.
    watchers: Mutex<HashMap<String, broadcast::Sender<()>>>,
    /// Games where the computer is choosing its move.
    thinking: Mutex<HashSet<String>>,
    /// Players waiting for an opponent, by the code of the invitation (empty for anybody).
    waiting: Mutex<HashMap<String, Waiting>>,
    searches: Arc<Semaphore>,
}

/// Gets the id of the game.
type Waiting = (User, oneshot::Sender<String>);

impl Live {
    pub fn new() -> Self {
        Live {
            watchers: Mutex::default(),
            thinking: Mutex::default(),
            waiting: Mutex::default(),
            searches: Arc::new(Semaphore::new(MAX_SEARCHES)),
        }
    }

    fn watch(&self, game_id: &str) -> broadcast::Receiver<()> {
        lock(&self.watchers)
            .entry(game_id.into())
            .or_insert_with(|| broadcast::channel(8).0)
            .subscribe()
    }

    fn notify(&self, game_id: &str) {
        let mut watchers = lock(&self.watchers);
        if let Some(sender) = watchers.get(game_id)
            && sender.send(()).is_err()
        {
            watchers.remove(game_id); // nobody is watching anymore
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Deserialize)]
pub struct NewGame {
    difficulty: u8,
}

/// Starts a game against the computer.
pub async fn create(
    State(app): State<AppState>,
    user: User,
    Json(new): Json<NewGame>,
) -> Result<Json<GameView>, ApiError> {
    if new.difficulty > 2 {
        return Err(ApiError::BadRequest("bad_difficulty"));
    }
    let game = Game::new(
        new_id(),
        [Some(user.id.clone()), None],
        Some(new.difficulty),
    );
    app.db.insert_game(&game)?;
    Ok(Json(view(&app, &user, &game.id)?))
}

pub async fn list(
    State(app): State<AppState>,
    user: User,
) -> Result<Json<Vec<GameView>>, ApiError> {
    let games = app.db.games_of(&user.id)?;
    let views = games.into_iter().filter_map(|record| {
        let player = record.game.player_of(&user.id)?;
        Some(GameView::new(record, player))
    });
    Ok(Json(views.collect()))
}

pub async fn get(
    State(app): State<AppState>,
    user: User,
    Path(id): Path<String>,
) -> Result<Json<GameView>, ApiError> {
    Ok(Json(view(&app, &user, &id)?))
}

pub async fn make_move(
    State(app): State<AppState>,
    user: User,
    Path(id): Path<String>,
    Json(action): Json<Action>,
) -> Result<Json<GameView>, ApiError> {
    app.db
        .update_game(&id, |game| {
            let player = game.player_of(&user.id).ok_or(ApiError::NotFound)?;
            game.apply(player, action, |word| app.engine.contains(word))?;
            Ok::<_, ApiError>(())
        })?
        .ok_or(ApiError::NotFound)??;
    app.live.notify(&id);
    let view = view(&app, &user, &id)?;
    start_computer(&app, &id);
    Ok(Json(view))
}

/// Wins a game that the opponent left.
pub async fn claim(
    State(app): State<AppState>,
    user: User,
    Path(id): Path<String>,
) -> Result<Json<GameView>, ApiError> {
    let (record, player) = find(&app, &user, &id)?;
    app.db
        .update_game(&id, |game| {
            // the opponent may have played in the meantime
            let played = game.moves.len() != record.game.moves.len();
            game.claim(player, if played { 0 } else { record.idle })
        })?
        .ok_or(ApiError::NotFound)??;
    app.live.notify(&id);
    Ok(Json(view(&app, &user, &id)?))
}

/// Finds the game of the user. Games of other people look like they don't exist.
fn find(app: &AppState, user: &User, id: &str) -> Result<(GameRecord, Player), ApiError> {
    let record = app.db.game(id)?.ok_or(ApiError::NotFound)?;
    let player = record.game.player_of(&user.id).ok_or(ApiError::NotFound)?;
    Ok((record, player))
}

fn view(app: &AppState, user: &User, id: &str) -> Result<GameView, ApiError> {
    let (record, player) = find(app, user, id)?;
    Ok(GameView::new(record, player))
}

/// Sends the state of the game right away and after every change.
pub async fn live(
    State(app): State<AppState>,
    user: User,
    Path(id): Path<String>,
    upgrade: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    find(&app, &user, &id)?;
    // the computer may owe a move, for example after a restart of the server
    start_computer(&app, &id);
    Ok(upgrade.on_upgrade(async move |socket| watch(app, user, id, socket).await))
}

async fn watch(app: AppState, user: User, id: String, mut socket: WebSocket) {
    let mut changes = app.live.watch(&id);
    loop {
        let state = match view(&app, &user, &id) {
            Ok(state) => state,
            Err(error) => return tracing::error!("game {id}: {error:?}"),
        };
        if send_json(&mut socket, &state).await.is_err() {
            return;
        }
        loop {
            tokio::select! {
                change = changes.recv() => match change {
                    // after missing some changes the current state is still enough
                    Ok(()) | Err(broadcast::error::RecvError::Lagged(_)) => break,
                    Err(broadcast::error::RecvError::Closed) => return,
                },
                message = socket.recv() => if !matches!(message, Some(Ok(_))) {
                    return;
                },
            }
        }
    }
}

async fn send_json(socket: &mut WebSocket, value: &impl Serialize) -> Result<(), axum::Error> {
    let json = serde_json::to_string(value).map_err(axum::Error::new)?;
    socket.send(Message::Text(json.into())).await
}

/// If it is the computer's turn, plays it in the background.
fn start_computer(app: &AppState, id: &str) {
    let computers_turn = |app: &AppState| match app.db.game(id) {
        Ok(record) => record.is_some_and(|r| r.game.is_computers_turn()),
        Err(error) => {
            tracing::error!("game {id}: {error}");
            false
        }
    };
    if !computers_turn(app) || !lock(&app.live.thinking).insert(id.into()) {
        return;
    }
    let (app, id) = (app.clone(), id.to_string());
    tokio::spawn(async move {
        let result = play_computer(&app, &id).await;
        lock(&app.live.thinking).remove(&id);
        app.live.notify(&id);
        match result {
            // the player may have answered before the game was taken off the list
            Ok(()) => start_computer(&app, &id),
            Err(error) => tracing::error!("the computer failed to play in {id}: {error:?}"),
        }
    });
}

async fn play_computer(app: &AppState, id: &str) -> Result<(), ApiError> {
    let Some(GameRecord { game, .. }) = app.db.game(id)? else {
        return Ok(());
    };
    let strategy = match game.difficulty {
        Some(0) => Strategy::Greedy,
        Some(2) => Strategy::Deep,
        _ => Strategy::Static,
    };
    let action = match computer_action(app, game.clone(), strategy).await {
        Ok(action) => action,
        // a crash of the engine must not leave the player waiting forever
        Err(error) => {
            tracing::error!("{strategy:?} search failed in {id}: {error:?}");
            computer_action(app, game.clone(), Strategy::Greedy)
                .await
                .unwrap_or(Action::Pass)
        }
    };
    let result = app.db.update_game(id, |current| {
        // the player may have resigned in the meantime
        if current.end.is_some() || current.moves.len() != game.moves.len() {
            return Ok(());
        }
        current.apply(current.turn(), action, |word| app.engine.contains(word))
    })?;
    if let Some(result) = result {
        result?;
    }
    Ok(())
}

async fn computer_action(
    app: &AppState,
    game: Game,
    strategy: Strategy,
) -> Result<Action, ApiError> {
    search(app, move |engine| {
        let board = game.board();
        engine
            .find_moves(&game.position(), strategy, COMPUTER_CANDIDATES)
            .iter()
            .map(tiles_of)
            .find(|tiles| evaluate(&board, tiles, |word| engine.contains(word)).is_ok())
            .map_or_else(|| without_word(&game), |tiles| Action::Play { tiles })
    })
    .await
}

/// The computer has no word to play: it exchanges everything but jokers, if the bag allows it.
fn without_word(game: &Game) -> Action {
    let letters = game.racks[game.turn()].replace('*', "");
    if letters.is_empty() || game.bag.chars().count() < letters.chars().count() {
        return Action::Pass;
    }
    Action::Exchange { letters }
}

/// Runs the engine outside of the async threads. The permit is held until the computation ends,
/// even if nobody waits for the result anymore.
async fn search<T: Send + 'static>(
    app: &AppState,
    compute: impl FnOnce(&Engine) -> T + Send + 'static,
) -> Result<T, ApiError> {
    let permit = app.live.searches.clone().acquire_owned().await;
    let permit = permit.expect("the semaphore is never closed");
    let engine = app.engine.clone();
    let result = spawn_blocking(move || {
        let _permit = permit;
        compute(&engine)
    });
    Ok(result.await?)
}

#[derive(Deserialize)]
pub struct AnalysisRequest {
    /// How many moves were played before the analysed position.
    moves: usize,
    deep: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    word: String,
    row: usize,
    col: usize,
    direction: crate::game::Direction,
    score: usize,
    value: f64,
    /// Which search produced `value`.
    method: Method,
    leave: String,
    tiles: Vec<PlacedTile>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum Method {
    Static,
    MonteCarlo,
    AlphaBeta,
}

/// The best moves in a position of a finished game.
pub async fn analyse(
    State(app): State<AppState>,
    user: User,
    Path(id): Path<String>,
    Json(request): Json<AnalysisRequest>,
) -> Result<Json<Vec<Candidate>>, ApiError> {
    let (GameRecord { game, .. }, _) = find(&app, &user, &id)?;
    if game.end.is_none() {
        return Err(ApiError::Conflict("game_running")); // it would be cheating
    }
    if request.moves > game.moves.len() {
        return Err(ApiError::BadRequest("no_such_move"));
    }
    let position = game.past_position(request.moves);
    if position.rack.is_empty() {
        return Ok(Json(vec![]));
    }
    let strategy = if request.deep {
        Strategy::Deep
    } else {
        Strategy::Static
    };
    let plays = search(&app, move |engine| {
        engine.find_moves(&position, strategy, ANALYSIS_MOVES)
    })
    .await?;
    Ok(Json(plays.iter().map(candidate).collect()))
}

fn candidate(play: &mentat::ScrabblePlay) -> Candidate {
    use crate::game::Direction;
    let horizontal = play.direction == mentat::board::Direction::Horizontal;
    let (line, along) = play.position;
    let (row, col) = if horizontal {
        (line, along)
    } else {
        (along, line)
    };
    let (value, method) = if play.monte_carlo_value == 0.0 {
        (play.value, Method::Static)
    } else if play.value < 0.0 {
        (play.monte_carlo_value, Method::AlphaBeta)
    } else {
        (play.monte_carlo_value, Method::MonteCarlo)
    };
    let leave: String = play
        .rack_leave
        .iter()
        .flat_map(|(&letter, &count)| std::iter::repeat_n(letter, count))
        .collect();
    Candidate {
        word: play.word.clone(),
        row,
        col,
        direction: if horizontal {
            Direction::Horizontal
        } else {
            Direction::Vertical
        },
        score: play.score,
        value,
        method,
        leave: crate::game::sort_letters(&leave),
        tiles: tiles_of(play),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Matched {
    game_id: String,
}

#[derive(Deserialize)]
pub struct Invitation {
    /// Only people with the same code meet.
    #[serde(default)]
    code: String,
}

/// Waits for an opponent. Sends the id of the game and closes the connection.
pub async fn matchmaking(
    State(app): State<AppState>,
    user: User,
    Query(Invitation { code }): Query<Invitation>,
    upgrade: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    if code.len() > 40 {
        return Err(ApiError::NotFound);
    }
    Ok(upgrade.on_upgrade(async move |mut socket| {
        let mut matched = match enqueue(&app, user, code) {
            Ok(matched) => matched,
            Err(error) => return tracing::error!("matchmaking: {error:?}"),
        };
        let game_id = loop {
            tokio::select! {
                result = &mut matched => match result {
                    Ok(game_id) => break game_id,
                    Err(_) => return, // the same user started waiting in another tab
                },
                // dropping the receiver takes the player out of the queue
                message = socket.recv() => if !matches!(message, Some(Ok(_))) {
                    return;
                },
            }
        };
        if send_json(&mut socket, &Matched { game_id }).await.is_ok() {
            let _ = socket.send(Message::Close(None)).await;
        }
    }))
}

fn enqueue(
    app: &AppState,
    user: User,
    code: String,
) -> Result<oneshot::Receiver<String>, ApiError> {
    let (sender, receiver) = oneshot::channel();
    let mut waiting = lock(&app.live.waiting);
    waiting.retain(|_, (_, sender)| !sender.is_closed());
    // back to an unfinished game instead of a new one
    if code.is_empty()
        && let Some(game_id) = app.db.running_online_game(&user.id)?
    {
        let _ = sender.send(game_id);
        return Ok(receiver);
    }
    match waiting.remove(&code) {
        Some((opponent, their_sender)) if opponent.id != user.id => {
            let game = Game::new(new_id(), [Some(opponent.id), Some(user.id)], None);
            app.db.insert_game(&game)?;
            let _ = their_sender.send(game.id.clone());
            let _ = sender.send(game.id);
        }
        _ => {
            waiting.insert(code, (user, sender));
        }
    }
    Ok(receiver)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_computer_exchanges_letters_without_a_word() {
        let mut game = Game::new("g".into(), [None, None], Some(0));
        game.racks[0] = "LDCM*BŤ".into();
        let Action::Exchange { letters } = without_word(&game) else {
            panic!("should exchange");
        };
        assert_eq!(letters, "LDCMBŤ");
        game.apply(0, Action::Exchange { letters }, |_| true)
            .unwrap();

        game.racks[1] = "LDCM*BŤ".into();
        game.bag = "ABC".into();
        assert!(matches!(without_word(&game), Action::Pass));
    }
}
