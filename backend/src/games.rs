//! Playing: starting games, moves, the computer opponent, live updates and analysis.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use axum::Json;
use axum::body::Bytes;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use mentat::engine::{self, Choice, Effort, Engine, Strategy};
use serde::{Deserialize, Serialize};
use tokio::sync::{Semaphore, broadcast, oneshot};
use tokio::task::spawn_blocking;
use tokio::time::{Instant, Interval, interval_at};

use crate::AppState;
use crate::db::{GameRecord, User, new_id};
use crate::error::ApiError;
use crate::game::{
    Action, Board, Game, MoveError, MoveKind, Play, Player, RACK_SIZE, evaluate, placed_tiles,
    sort_letters,
};
use crate::notify;
use crate::tickets::Holder;
use crate::view::GameView;

const ANALYSIS_MOVES: usize = 30;
/// Positions computed at the same time. They share the processor.
const MAX_SEARCHES: usize = 2;
/// The hard opponent and the thorough analysis answer in this time.
const SEARCH_TIME: Duration = Duration::from_secs(5);
/// The quick analysis goes through whole games. It only has to search when the bag is empty.
const QUICK_TIME: Duration = Duration::from_secs(2);
/// Tries of each move in a simulation, if there is enough time.
const TRIES: usize = 600;
/// Proxies close connections that are silent for too long.
const HEARTBEAT: Duration = Duration::from_secs(25);

/// Nobody should be matched with a phone that isn't there anymore.
const WAITING_HEARTBEAT: Duration = Duration::from_secs(5);

/// State that doesn't need to survive a restart.
pub struct Live {
    /// Signals a change of the game to everybody who watches it.
    watchers: Mutex<HashMap<String, broadcast::Sender<()>>>,
    /// Who is looking at which game: ids of the game and the user.
    present: Mutex<HashMap<(String, String), Looking>>,
    /// Games where the computer is choosing its move.
    thinking: Mutex<HashSet<String>>,
    /// The player waiting for any opponent.
    waiting: Mutex<Option<InQueue>>,
    searches: Arc<Semaphore>,
}

#[derive(Default)]
struct Looking {
    /// In how many windows.
    windows: usize,
    /// How many moves the browser has confirmed to show.
    seen: usize,
}

/// Gets the id of the game.
type InQueue = (User, oneshot::Sender<String>);

impl Live {
    pub fn new() -> Self {
        Live {
            watchers: Mutex::default(),
            present: Mutex::default(),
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

    pub fn is_watching(&self, game_id: &str, user_id: &str) -> bool {
        lock(&self.present).contains_key(&(game_id.into(), user_id.into()))
    }

    /// Does the user have this many moves on the screen?
    pub fn has_seen(&self, game_id: &str, user_id: &str, moves: usize) -> bool {
        lock(&self.present)
            .get(&(game_id.into(), user_id.into()))
            .is_some_and(|looking| looking.seen >= moves)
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
    if new.difficulty > 4 {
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

#[derive(Deserialize)]
pub struct NewMove {
    #[serde(flatten)]
    action: Action,
    /// Number of moves the player knew about. A move sent again after a lost answer mustn't be
    /// played as another one.
    after: Option<usize>,
}

pub async fn make_move(
    State(app): State<AppState>,
    user: User,
    Path(id): Path<String>,
    Json(NewMove { action, after }): Json<NewMove>,
) -> Result<Json<GameView>, ApiError> {
    app.db
        .update_game(&id, |game| {
            let player = game.player_of(&user.id).ok_or(ApiError::NotFound)?;
            if after.is_some_and(|after| after != game.moves.len()) {
                return Err(ApiError::Conflict("already_moved"));
            }
            game.apply(player, action, |word| app.engine.contains(word))?;
            Ok::<_, ApiError>(())
        })?
        .ok_or(ApiError::NotFound)??;
    app.live.notify(&id);
    notify::announce(&app, &id, &user.id);
    let view = view(&app, &user, &id)?;
    if view.is_over() {
        // both would know from the result that there is another game, but not who starts
        announce_next(&app, &id, &user)?;
    }
    start_computer(&app, &id);
    Ok(Json(view))
}

/// Tells the opponent that the next game of the league waits for them, if they start it.
fn announce_next(app: &AppState, id: &str, by: &User) -> Result<(), ApiError> {
    if let Some(next) = app.db.next_in_league(id)?
        && let Some(GameRecord { game, .. }) = app.db.game(&next)?
        && game.player_of(&by.id) != Some(game.turn())
    {
        notify::announce(app, &next, &by.id);
    }
    Ok(())
}

#[derive(Deserialize)]
pub struct Words {
    words: Vec<String>,
}

/// Which of the words aren't in the dictionary, so that players know before they play them.
/// The page about the dictionary asks too, also for visitors without an account.
pub async fn unknown_words(
    State(app): State<AppState>,
    Json(Words { mut words }): Json<Words>,
) -> Result<Json<Vec<String>>, ApiError> {
    // seven tiles make at most eight words
    if words.len() > RACK_SIZE + 1 {
        return Err(ApiError::BadRequest("too_many_words"));
    }
    words.retain(|word| !app.engine.contains(word));
    Ok(Json(words))
}

/// A good move for the player. Only against the computer, where it isn't unfair to anybody.
pub async fn hint(
    State(app): State<AppState>,
    user: User,
    Path(id): Path<String>,
) -> Result<Json<Candidate>, ApiError> {
    let (GameRecord { game, .. }, player) = find(&app, &user, &id)?;
    if game.difficulty.is_none() {
        return Err(ApiError::Conflict("no_hints"));
    }
    if game.end.is_some() {
        return Err(MoveError::GameOver.into());
    }
    if game.turn() != player {
        return Err(MoveError::NotYourTurn.into());
    }
    let best = search(&app, move |engine| {
        let found = engine.find(&game.position(), Strategy::Static, effort(QUICK_TIME), None);
        let best = found.into_iter().next()?;
        candidate(engine, &game.board(), best, false)
    });
    Ok(Json(best.await?.ok_or(ApiError::NotFound)?))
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
    notify::announce(&app, &id, &user.id);
    Ok(Json(view(&app, &user, &id)?))
}

#[derive(Serialize)]
pub struct Waiting {
    count: usize,
}

/// In how many games other people wait for the user, for the icon of the app.
pub async fn waiting(State(app): State<AppState>, user: User) -> Result<Json<Waiting>, ApiError> {
    let count = app.db.waiting_for(&user.id)?;
    Ok(Json(Waiting { count }))
}

/// Starts another game of the same friends. Both of them get the same one. In a league it has
/// already started.
pub async fn rematch(
    State(app): State<AppState>,
    user: User,
    Path(id): Path<String>,
) -> Result<Json<GameId>, ApiError> {
    let (GameRecord { game, .. }, _) = find(&app, &user, &id)?;
    let (true, Some(_), [Some(first), Some(second)]) = (game.untimed, game.end, game.players)
    else {
        return Err(ApiError::Conflict("no_rematch"));
    };
    if let Some(game_id) = app.db.next_in_league(&id)? {
        return Ok(Json(GameId { game_id }));
    }
    let (game_id, new) = app.db.game_of_friends([second, first])?;
    if new {
        notify::announce(&app, &game_id, &user.id);
    }
    Ok(Json(GameId { game_id }))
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
    Holder(user): Holder,
    Path(id): Path<String>,
    upgrade: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    find(&app, &user, &id)?;
    // the computer may owe a move, for example after a restart of the server
    start_computer(&app, &id);
    Ok(upgrade.on_upgrade(async move |socket| watch(app, user, id, socket).await))
}

/// Counts somebody as looking at the game until they hide it or it is dropped.
struct Presence {
    live: Arc<Live>,
    key: (String, String),
    here: bool,
}

impl Presence {
    fn new(live: Arc<Live>, game_id: &str, user_id: &str) -> Self {
        let key = (game_id.to_string(), user_id.to_string());
        let mut presence = Presence {
            live,
            key,
            here: false,
        };
        presence.set(true);
        presence
    }

    fn set(&mut self, here: bool) {
        if here == self.here {
            return;
        }
        self.here = here;
        let mut present = lock(&self.live.present);
        let looking = present.entry(self.key.clone()).or_default();
        if here {
            looking.windows += 1;
        } else {
            looking.windows -= 1;
            if looking.windows == 0 {
                present.remove(&self.key);
            }
        }
    }

    fn saw(&mut self, moves: usize) {
        self.set(true);
        if let Some(looking) = lock(&self.live.present).get_mut(&self.key) {
            looking.seen = looking.seen.max(moves);
        }
    }
}

impl Drop for Presence {
    fn drop(&mut self) {
        self.set(false);
    }
}

async fn watch(app: AppState, user: User, id: String, mut socket: WebSocket) {
    let mut presence = Presence::new(app.live.clone(), &id, &user.id);
    // a phone that lost its signal doesn't say goodbye, but it stops answering
    let mut heard = Instant::now();
    let mut changes = app.live.watch(&id);
    let mut heartbeat = heartbeat(HEARTBEAT);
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
                message = socket.recv() => {
                    let Some(Ok(message)) = message else {
                        return;
                    };
                    heard = Instant::now();
                    let Message::Text(text) = message else {
                        continue;
                    };
                    match text.as_str() {
                        // the page got hidden
                        "away" => presence.set(false),
                        // is the connection alive? the state is the answer
                        "check" => break,
                        text => match text.strip_prefix("seen ").map(str::parse) {
                            Some(Ok(moves)) => presence.saw(moves),
                            _ => presence.set(true),
                        },
                    }
                }
                _ = heartbeat.tick() => {
                    if heard.elapsed() > HEARTBEAT * 2 || ping(&mut socket).await.is_err() {
                        return;
                    }
                }
            }
        }
    }
}

fn heartbeat(period: Duration) -> Interval {
    interval_at(Instant::now() + period, period)
}

async fn ping(socket: &mut WebSocket) -> Result<(), axum::Error> {
    socket.send(Message::Ping(Bytes::new())).await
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
        // added later, so they aren't the lowest numbers
        Some(3) => Strategy::Casual,
        Some(4) => Strategy::Amateur,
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
        let found = engine.find(&game.position(), strategy, effort(SEARCH_TIME), None);
        match found.into_iter().next().map(|best| best.choice) {
            Some(Choice::Play(tiles)) => Action::Play {
                tiles: placed_tiles(&tiles),
            },
            Some(Choice::Exchange(letters)) => Action::Exchange { letters },
            Some(Choice::Pass) | None => without_word(&game),
        }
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

fn effort(time: Duration) -> Effort {
    let processors = std::thread::available_parallelism().map_or(1, |count| count.get());
    Effort {
        time,
        threads: (processors / MAX_SEARCHES).max(1),
        tries: TRIES,
    }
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
    #[serde(flatten)]
    choice: MoveKind,
    value: f64,
    /// Chance to win from 0 to 1, `None` when it wasn't computed.
    chance: Option<f64>,
    /// Standard error of the difference from the best value.
    error: f64,
    /// Which search produced `value`.
    method: Method,
    /// Letters that stay on the rack.
    leave: String,
    /// The move that was really played.
    played: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum Method {
    Static,
    Simulation,
    Exact,
    Search,
}

/// All that is already known about a finished game, so that the next visit doesn't ask for every
/// position alone.
pub async fn saved_analyses(
    State(app): State<AppState>,
    user: User,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let (GameRecord { game, .. }, _) = find(&app, &user, &id)?;
    if game.end.is_none() {
        return Err(ApiError::Conflict("game_running"));
    }
    let analyses = app.db.analyses(&id)?;
    let items = analyses.into_iter().map(|(position, deep, candidates)| {
        format!(r#"{{"position":{position},"deep":{deep},"candidates":{candidates}}}"#)
    });
    let json = format!("[{}]", items.collect::<Vec<_>>().join(","));
    Ok(([(CONTENT_TYPE, "application/json")], json))
}

/// The best moves in a position of a finished game. They are saved: the next visit, also of the
/// other player, gets them at once.
pub async fn analyse(
    State(app): State<AppState>,
    user: User,
    Path(id): Path<String>,
    Json(request): Json<AnalysisRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let as_json = |json: String| ([(CONTENT_TYPE, "application/json")], json);
    let (GameRecord { game, .. }, _) = find(&app, &user, &id)?;
    if game.end.is_none() {
        return Err(ApiError::Conflict("game_running")); // it would be cheating
    }
    if request.moves > game.moves.len() {
        return Err(ApiError::BadRequest("no_such_move"));
    }
    if let Some(saved) = app.db.analysis(&id, request.moves, request.deep)? {
        return Ok(as_json(saved));
    }
    let position = game.position_after(request.moves);
    if position.rack.is_empty() {
        return Ok(as_json("[]".into()));
    }
    // with an empty bag the exact result is known right away
    let strategy = if request.deep || position.unseen.chars().count() <= RACK_SIZE {
        Strategy::Deep
    } else {
        Strategy::Static
    };
    let effort = effort(if request.deep {
        SEARCH_TIME
    } else {
        QUICK_TIME
    });
    let played = played_choice(&game, request.moves);
    let board = game.board_after(request.moves);
    let db = app.db.clone();
    // saved right there, also for somebody who left in the meantime
    let json = search(&app, move |engine| {
        let found = engine.find(&position, strategy, effort, played.as_ref());
        let candidates = found.into_iter().enumerate().filter_map(|(index, found)| {
            let played = played.as_ref().is_some_and(|p| p.is_same(&found.choice));
            (index < ANALYSIS_MOVES || played)
                .then(|| candidate(engine, &board, found, played))
                .flatten()
        });
        let json = serde_json::to_string(&candidates.collect::<Vec<_>>())
            .map_err(|error| ApiError::Internal(error.into()))?;
        db.save_analysis(&id, request.moves, request.deep, &json)?;
        Ok::<_, ApiError>(json)
    })
    .await??;
    Ok(as_json(json))
}

/// `None` for resigning and for exchanges where nobody knows the letters.
fn played_choice(game: &Game, index: usize) -> Option<Choice> {
    match &game.moves.get(index)?.kind {
        MoveKind::Play(play) => {
            let tiles = play.tiles.iter().map(|tile| engine::Tile {
                row: tile.row,
                col: tile.col,
                letter: tile.letter,
                joker: tile.joker,
            });
            Some(Choice::Play(tiles.collect()))
        }
        MoveKind::Exchange { letters, .. } => {
            (!letters.is_empty()).then(|| Choice::Exchange(letters.clone()))
        }
        MoveKind::Pass => Some(Choice::Pass),
        MoveKind::Resign => None,
    }
}

fn candidate(
    engine: &Engine,
    board: &Board,
    found: engine::Candidate,
    played: bool,
) -> Option<Candidate> {
    let choice = match found.choice {
        Choice::Play(tiles) => {
            let is_word = |word: &str| engine.contains(word);
            let play: Play = evaluate(board, &placed_tiles(&tiles), is_word).ok()?;
            MoveKind::Play(play)
        }
        Choice::Exchange(letters) => MoveKind::Exchange {
            count: letters.chars().count(),
            letters: sort_letters(&letters),
        },
        Choice::Pass => MoveKind::Pass,
    };
    Some(Candidate {
        choice,
        value: found.value,
        chance: found.chance,
        error: found.error,
        method: match found.method {
            engine::Method::Static => Method::Static,
            engine::Method::Simulation => Method::Simulation,
            engine::Method::Exact => Method::Exact,
            engine::Method::Search => Method::Search,
        },
        leave: sort_letters(&found.leave),
        played,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameId {
    pub game_id: String,
}

/// Waits for an opponent. Sends the id of the game and closes the connection.
pub async fn matchmaking(
    State(app): State<AppState>,
    Holder(user): Holder,
    upgrade: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    Ok(upgrade.on_upgrade(async move |mut socket| {
        let mut matched = match enqueue(&app, user) {
            Ok(matched) => matched,
            Err(error) => return tracing::error!("matchmaking: {error:?}"),
        };
        let mut heard = Instant::now();
        let mut heartbeat = heartbeat(WAITING_HEARTBEAT);
        let game_id = loop {
            tokio::select! {
                result = &mut matched => match result {
                    Ok(game_id) => break game_id,
                    Err(_) => return, // the same user started waiting in another tab
                },
                // dropping the receiver takes the player out of the queue
                message = socket.recv() => {
                    if !matches!(message, Some(Ok(_))) {
                        return;
                    }
                    heard = Instant::now();
                }
                _ = heartbeat.tick() => {
                    let silent = heard.elapsed() > WAITING_HEARTBEAT * 3;
                    if silent || ping(&mut socket).await.is_err() {
                        return;
                    }
                }
            }
        };
        if send_json(&mut socket, &GameId { game_id }).await.is_ok() {
            let _ = socket.send(Message::Close(None)).await;
        }
    }))
}

fn enqueue(app: &AppState, user: User) -> Result<oneshot::Receiver<String>, ApiError> {
    let (sender, receiver) = oneshot::channel();
    let mut waiting = lock(&app.live.waiting);
    // back to an unfinished game instead of a new one
    if let Some(game_id) = app.db.running_online_game(&user.id)? {
        let _ = sender.send(game_id);
        return Ok(receiver);
    }
    match waiting.take() {
        Some((opponent, their_sender)) if opponent.id != user.id && !their_sender.is_closed() => {
            let game = Game::new(new_id(), [Some(opponent.id), Some(user.id)], None);
            app.db.insert_game(&game)?;
            let _ = their_sender.send(game.id.clone());
            let _ = sender.send(game.id);
        }
        _ => {
            *waiting = Some((user, sender));
        }
    }
    Ok(receiver)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_confirmed_move_counts_as_seen() {
        let live = Arc::new(Live::new());
        let mut phone = Presence::new(live.clone(), "g", "u");
        assert!(live.is_watching("g", "u") && !live.has_seen("g", "u", 1));
        phone.saw(1);
        assert!(live.has_seen("g", "u", 1) && !live.has_seen("g", "u", 2));
        phone.set(false);
        assert!(!live.is_watching("g", "u") && !live.has_seen("g", "u", 1));
        phone.saw(2);
        assert!(live.has_seen("g", "u", 2));
        drop(phone);
        assert!(!live.is_watching("g", "u"));
    }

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
