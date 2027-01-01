//! Leagues: everybody plays everybody all the time. There is always one running game of each two
//! members, and when it ends, the next one starts by itself. A league has no end. Its code is in
//! the link by which others join it.

use std::collections::HashMap;

use axum::Json;
use axum::extract::{Path, State};
use axum::response::IntoResponse;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::auth::Visitor;
use crate::db::{Db, User, insert_game, new_code, new_id};
use crate::error::{ApiError, DONE, Done};
use crate::game::Game;
use crate::invitations::manifest_for;
use crate::notify;

/// Everybody has a game with all the others, more would be too many.
const MAX_MEMBERS: usize = 10;
/// Leagues of one player.
const MAX_LEAGUES: usize = 10;
const MAX_NAME: usize = 30;
/// Finished games that are listed.
const RESULTS: usize = 10;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeagueView {
    id: String,
    name: String,
    /// Is the user in it? Others see just the names, so that they know where they are invited.
    member: bool,
    /// The best first.
    players: Vec<Standing>,
    /// The longest waiting first.
    running: Vec<Match>,
    /// The newest first.
    finished: Vec<Match>,
}

#[derive(Serialize)]
pub struct Standing {
    nickname: String,
    me: bool,
    won: u32,
    drawn: u32,
    lost: u32,
    /// Points in an average game.
    average: f64,
}

/// A game as everybody in the league sees it, without letters.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    /// Only players can open it.
    id: Option<String>,
    players: [Side; 2],
}

#[derive(Serialize)]
pub struct Side {
    nickname: String,
    me: bool,
    score: i32,
    /// On turn, or the winner.
    active: bool,
}

#[derive(Deserialize)]
pub struct NewLeague {
    name: String,
}

pub async fn create(
    State(app): State<AppState>,
    user: User,
    Json(NewLeague { name }): Json<NewLeague>,
) -> Result<Json<LeagueView>, ApiError> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if !(1..=MAX_NAME).contains(&name.chars().count()) || name.contains(char::is_control) {
        return Err(ApiError::BadRequest("bad_league_name"));
    }
    let id = app
        .db
        .create_league(&user.id, &name)?
        .ok_or(ApiError::Conflict("too_many_leagues"))?;
    view(&app, Some(&user), &id)
}

pub async fn list(
    State(app): State<AppState>,
    user: User,
) -> Result<Json<Vec<LeagueView>>, ApiError> {
    Ok(Json(app.db.leagues_of(&user.id)?))
}

pub async fn get(
    State(app): State<AppState>,
    Visitor(user): Visitor,
    Path(id): Path<String>,
) -> Result<Json<LeagueView>, ApiError> {
    view(&app, user.as_ref(), &id)
}

/// Starts a game with every member. Those who are already in just get the league.
pub async fn join(
    State(app): State<AppState>,
    user: User,
    Path(id): Path<String>,
) -> Result<Json<LeagueView>, ApiError> {
    let started = app
        .db
        .join_league(&id, &user.id)?
        .ok_or(ApiError::NotFound)?
        .map_err(ApiError::Conflict)?;
    for game_id in started {
        notify::announce(&app, &game_id, &user.id);
    }
    view(&app, Some(&user), &id)
}

/// The running games can be finished, but no others start.
pub async fn leave(
    State(app): State<AppState>,
    user: User,
    Path(id): Path<String>,
) -> Result<Done, ApiError> {
    app.db.leave_league(&id, &user.id)?;
    Ok(DONE)
}

/// Like for an invitation to a game.
pub async fn manifest(Path(id): Path<String>) -> Result<impl IntoResponse, ApiError> {
    manifest_for("liga", &id)
}

fn view(app: &AppState, user: Option<&User>, id: &str) -> Result<Json<LeagueView>, ApiError> {
    let user_id = user.map_or("", |user| &user.id);
    let league = app.db.league(id, user_id)?.ok_or(ApiError::NotFound)?;
    Ok(Json(league))
}

impl Db {
    /// Returns its id, or `None` if the user has too many.
    pub fn create_league(&self, user_id: &str, name: &str) -> rusqlite::Result<Option<String>> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        if leagues(&tx, user_id)?.len() >= MAX_LEAGUES {
            return Ok(None);
        }
        let id = new_code();
        tx.execute("INSERT INTO leagues (id, name) VALUES (?, ?)", [&id, name])?;
        tx.execute(
            "INSERT INTO league_members (league_id, user_id) VALUES (?, ?)",
            [&id, user_id],
        )?;
        tx.commit()?;
        Ok(Some(id))
    }

    pub fn leagues_of(&self, user_id: &str) -> rusqlite::Result<Vec<LeagueView>> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        leagues(&tx, user_id)?
            .iter()
            .filter_map(|id| load(&tx, id, user_id).transpose())
            .collect()
    }

    /// The league as the user sees it.
    pub fn league(&self, id: &str, user_id: &str) -> rusqlite::Result<Option<LeagueView>> {
        load(&self.lock().transaction()?, id, user_id)
    }

    /// Returns the games that started, or the reason why the user can't join. `None` means that
    /// the league doesn't exist.
    pub fn join_league(
        &self,
        id: &str,
        user_id: &str,
    ) -> rusqlite::Result<Option<Result<Vec<String>, &'static str>>> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        let exists = tx
            .prepare("SELECT 1 FROM leagues WHERE id = ?")?
            .exists([id])?;
        if !exists {
            return Ok(None);
        }
        let members = members(&tx, id)?;
        if members.iter().any(|(member, _)| member == user_id) {
            return Ok(Some(Ok(vec![])));
        }
        if members.len() >= MAX_MEMBERS {
            return Ok(Some(Err("league_full")));
        }
        if leagues(&tx, user_id)?.len() >= MAX_LEAGUES {
            return Ok(Some(Err("too_many_leagues")));
        }
        tx.execute(
            "INSERT INTO league_members (league_id, user_id) VALUES (?, ?)",
            [id, user_id],
        )?;
        let started = start_games(&tx, id)?;
        tx.commit()?;
        Ok(Some(Ok(started)))
    }

    pub fn leave_league(&self, id: &str, user_id: &str) -> rusqlite::Result<()> {
        self.lock().execute(
            "DELETE FROM league_members WHERE league_id = ? AND user_id = ?",
            [id, user_id],
        )?;
        Ok(())
    }

    /// The running game of the same two players in the same league.
    pub fn next_in_league(&self, game_id: &str) -> rusqlite::Result<Option<String>> {
        self.lock()
            .query_row(
                "SELECT next.id FROM games g
                 JOIN games next ON next.league_id = g.league_id AND next.end IS NULL
                   AND next.player1_id IN (g.player1_id, g.player2_id)
                   AND next.player2_id IN (g.player1_id, g.player2_id)
                 WHERE g.id = ?",
                [game_id],
                |row| row.get(0),
            )
            .optional()
    }
}

/// Starts the missing games, so that each two members have a running one. Returns their ids.
pub fn start_games(tx: &Transaction, league_id: &str) -> rusqlite::Result<Vec<String>> {
    let members = members(tx, league_id)?;
    // the first move is an advantage, so it goes around
    let mut starts: HashMap<String, usize> = tx
        .prepare("SELECT player1_id, count(*) FROM games WHERE league_id = ? GROUP BY player1_id")?
        .query_map([league_id], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let mut started = vec![];
    for (index, (first, _)) in members.iter().enumerate() {
        for (second, _) in &members[index + 1..] {
            let last: Option<(String, bool)> = tx
                .query_row(
                    "SELECT player1_id, end IS NULL FROM games
                     WHERE league_id = ?1
                       AND (player1_id, player2_id) IN (VALUES (?2, ?3), (?3, ?2))
                     ORDER BY end IS NULL DESC, rowid DESC LIMIT 1",
                    [league_id, first, second],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;
            let count = |id: &String| starts.get(id).copied().unwrap_or(0);
            let second_starts = match last {
                Some((_, true)) => continue,
                Some((starter, false)) => starter == *first,
                None => count(second) < count(first),
            };
            let players = if second_starts {
                [second.clone(), first.clone()]
            } else {
                [first.clone(), second.clone()]
            };
            *starts.entry(players[0].clone()).or_default() += 1;
            let game = Game::of_friends(new_id(), players);
            insert_game(tx, &game)?;
            tx.execute(
                "UPDATE games SET league_id = ? WHERE id = ?",
                [league_id, &game.id],
            )?;
            started.push(game.id);
        }
    }
    Ok(started)
}

/// Ids and nicknames.
fn members(connection: &Connection, league_id: &str) -> rusqlite::Result<Vec<(String, String)>> {
    connection
        .prepare(
            "SELECT u.id, u.nickname FROM league_members m JOIN users u ON u.id = m.user_id
             WHERE m.league_id = ? ORDER BY m.rowid",
        )?
        .query_map([league_id], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

fn leagues(connection: &Connection, user_id: &str) -> rusqlite::Result<Vec<String>> {
    connection
        .prepare("SELECT league_id FROM league_members WHERE user_id = ? ORDER BY rowid")?
        .query_map([user_id], |row| row.get(0))?
        .collect()
}

struct Row {
    id: String,
    players: [String; 2],
    nicknames: [String; 2],
    scores: [i32; 2],
    over: bool,
    winner: Option<usize>,
    moves: usize,
}

fn load(tx: &Transaction, id: &str, user_id: &str) -> rusqlite::Result<Option<LeagueView>> {
    let name = tx
        .query_row("SELECT name FROM leagues WHERE id = ?", [id], |row| {
            row.get(0)
        })
        .optional()?;
    let Some(name) = name else {
        return Ok(None);
    };
    let members = members(tx, id)?;
    let member = members.iter().any(|(member, _)| member == user_id);
    let games: Vec<Row> = if member {
        tx.prepare(
            "SELECT g.id, g.player1_id, g.player2_id, u1.nickname, u2.nickname, g.score1, g.score2,
                    g.end IS NOT NULL, json_extract(g.end, '$.winner'),
                    (SELECT count(*) FROM moves WHERE game_id = g.id)
             FROM games g
             JOIN users u1 ON u1.id = g.player1_id
             JOIN users u2 ON u2.id = g.player2_id
             WHERE g.league_id = ?
             ORDER BY g.moved_at, g.rowid",
        )?
        .query_map(params![id], |row| {
            Ok(Row {
                id: row.get(0)?,
                players: [row.get(1)?, row.get(2)?],
                nicknames: [row.get(3)?, row.get(4)?],
                scores: [row.get(5)?, row.get(6)?],
                over: row.get(7)?,
                winner: row.get(8)?,
                moves: row.get(9)?,
            })
        })?
        .collect::<Result<_, _>>()?
    } else {
        vec![]
    };

    let mut players: Vec<Standing> = members
        .into_iter()
        .map(|(member, nickname)| standing(&games, &member, nickname, member == user_id))
        .collect();
    // sorting keeps the order of joining for equal ones
    players.sort_by(|a, b| {
        let success = |s: &Standing| 2 * s.won + s.drawn;
        (success(b).cmp(&success(a)))
            .then(a.lost.cmp(&b.lost))
            .then(b.average.total_cmp(&a.average))
    });
    let (finished, running): (Vec<_>, Vec<_>) = games.into_iter().partition(|game| game.over);
    let show = |game: Row| {
        let active = if game.over {
            game.winner
        } else {
            Some(game.moves % 2)
        };
        let mine = game.players.iter().any(|player| player == user_id);
        let [first, second] = game.nicknames;
        let side = |index: usize, nickname| Side {
            nickname,
            me: game.players[index] == user_id,
            score: game.scores[index],
            active: active == Some(index),
        };
        Match {
            players: [side(0, first), side(1, second)],
            id: mine.then_some(game.id),
        }
    };
    Ok(Some(LeagueView {
        id: id.into(),
        name,
        member,
        players,
        running: running.into_iter().map(show).collect(),
        finished: finished.into_iter().rev().take(RESULTS).map(show).collect(),
    }))
}

fn standing(games: &[Row], user_id: &str, nickname: String, me: bool) -> Standing {
    let mut standing = Standing {
        nickname,
        me,
        won: 0,
        drawn: 0,
        lost: 0,
        average: 0.0,
    };
    let mut points = 0;
    for game in games.iter().filter(|game| game.over) {
        let Some(player) = game.players.iter().position(|player| player == user_id) else {
            continue;
        };
        points += game.scores[player];
        match game.winner {
            None => standing.drawn += 1,
            Some(winner) if winner == player => standing.won += 1,
            Some(_) => standing.lost += 1,
        }
    }
    let played = standing.won + standing.drawn + standing.lost;
    standing.average = f64::from(points) / f64::from(played.max(1));
    standing
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Action;

    fn players(db: &Db) -> [String; 3] {
        ["Jan", "Eva", "Ivo"].map(|name| {
            let user = db.register(None, name, &format!("{name}@novak.cz"), "hash");
            user.unwrap().unwrap().id
        })
    }

    fn resign(db: &Db, game_id: &str, player: usize) {
        db.update_game(game_id, |game| game.apply(player, Action::Resign, |_| true))
            .unwrap()
            .unwrap()
            .unwrap();
    }

    #[test]
    fn everybody_always_plays_everybody() {
        let db = Db::in_memory();
        let [jan, eva, ivo] = players(&db);
        let id = db.create_league(&jan, "Rodina").unwrap().unwrap();
        let join = |user: &str| db.join_league(&id, user).unwrap().unwrap().unwrap();
        assert_eq!(join(&eva).len(), 1);
        assert_eq!(join(&ivo).len(), 2);
        assert!(join(&ivo).is_empty());
        assert!(db.join_league("jiná", &ivo).unwrap().is_none());

        // everybody starts once
        let started: Vec<String> = [&jan, &eva, &ivo]
            .iter()
            .flat_map(|id| db.games_of(id).unwrap())
            .filter_map(|record| record.game.players[0].clone())
            .collect();
        for user in [&jan, &eva, &ivo] {
            assert_eq!(started.iter().filter(|id| *id == user).count(), 2);
        }

        // the next game starts by itself and the other one begins
        let record = &db.games_of(&jan).unwrap()[0];
        let old = &record.game;
        let loser = old.player_of(&jan).unwrap();
        resign(&db, &old.id, loser);
        let next = db.next_in_league(&old.id).unwrap().unwrap();
        let next = db.game(&next).unwrap().unwrap().game;
        assert_eq!(next.players[0], old.players[1]);
        assert_eq!(next.players[1], old.players[0]);

        let league = db.league(&id, &eva).unwrap().unwrap();
        assert!(league.member);
        assert_eq!(league.running.len(), 3);
        assert_eq!(league.finished.len(), 1);
        assert_eq!(league.players[0].won, 1);
        let last = &league.players[2];
        assert_eq!(
            (last.nickname.as_str(), last.lost, last.me),
            ("Jan", 1, false)
        );
        // only own games can be opened
        let own = league.running.iter().filter(|game| game.id.is_some());
        assert_eq!(own.count(), 2);

        // strangers see just the names
        let league = db.league(&id, "").unwrap().unwrap();
        assert!(!league.member && league.running.is_empty() && league.finished.is_empty());
        assert_eq!(league.players.len(), 3);
        assert_eq!(league.players.iter().map(|p| p.won).sum::<u32>(), 0);
    }

    #[test]
    fn no_game_starts_with_those_who_left() {
        let db = Db::in_memory();
        let [jan, eva, _] = players(&db);
        let id = db.create_league(&jan, "Rodina").unwrap().unwrap();
        let game = db
            .join_league(&id, &eva)
            .unwrap()
            .unwrap()
            .unwrap()
            .remove(0);
        db.leave_league(&id, &eva).unwrap();
        assert!(db.leagues_of(&eva).unwrap().is_empty());
        resign(&db, &game, 0);
        assert_eq!(db.next_in_league(&game).unwrap(), None);
        assert_eq!(db.league(&id, &jan).unwrap().unwrap().finished.len(), 1);

        // after a return they play again, and a game outside of the league is another one
        assert_eq!(
            db.join_league(&id, &eva).unwrap().unwrap().unwrap().len(),
            1
        );
        let (friendly, new) = db.game_of_friends([jan, eva]).unwrap();
        assert!(new);
        assert_eq!(db.next_in_league(&friendly).unwrap(), None);
    }

    #[test]
    fn leagues_have_limits() {
        let db = Db::in_memory();
        let [jan, eva, _] = players(&db);
        for _ in 0..MAX_LEAGUES {
            assert!(db.create_league(&jan, "Rodina").unwrap().is_some());
        }
        assert!(db.create_league(&jan, "Rodina").unwrap().is_none());
        let id = db.create_league(&eva, "Plná").unwrap().unwrap();
        for n in 1..MAX_MEMBERS {
            let user = db.register(None, &format!("h{n}"), &format!("h{n}@novak.cz"), "hash");
            let user = user.unwrap().unwrap();
            assert!(db.join_league(&id, &user.id).unwrap().unwrap().is_ok());
        }
        let late = db.register(None, "late", "late@novak.cz", "hash");
        let late = late.unwrap().unwrap();
        let answer = db.join_league(&id, &late.id).unwrap().unwrap();
        assert_eq!(answer, Err("league_full"));
    }
}
