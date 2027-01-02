//! SQLite storage.

use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mentat::engine::VERSION;
use rusqlite::types::Type;
use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::auth::random_token;
use crate::game::{Game, Move};
use crate::leagues::start_games;
use crate::push::{Keys, Subscription};

/// Each entry upgrades the schema by one version. Never edit an entry that was released.
const MIGRATIONS: &[&str] = &[
    "
    CREATE TABLE users (
        id            TEXT PRIMARY KEY,
        nickname      TEXT NOT NULL UNIQUE COLLATE NOCASE,
        email         TEXT UNIQUE COLLATE NOCASE, -- NULL for guests, like the password
        password_hash TEXT,
        created_at    INTEGER NOT NULL DEFAULT (unixepoch())
    ) STRICT;

    CREATE TABLE sessions (
        token_hash BLOB PRIMARY KEY,
        user_id    TEXT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
        expires_at INTEGER NOT NULL
    ) STRICT;

    CREATE TABLE games (
        id         TEXT PRIMARY KEY,
        player1_id TEXT NOT NULL REFERENCES users (id),
        player2_id TEXT REFERENCES users (id), -- NULL is the computer
        difficulty INTEGER,
        score1     INTEGER NOT NULL,
        score2     INTEGER NOT NULL,
        rack1      TEXT NOT NULL,
        rack2      TEXT NOT NULL,
        bag        TEXT NOT NULL,
        end        TEXT, -- JSON, NULL while the game is running
        created_at INTEGER NOT NULL DEFAULT (unixepoch())
    ) STRICT;
    CREATE INDEX games_player1 ON games (player1_id);
    CREATE INDEX games_player2 ON games (player2_id);

    CREATE TABLE moves (
        game_id TEXT NOT NULL REFERENCES games (id) ON DELETE CASCADE,
        number  INTEGER NOT NULL,
        player  INTEGER NOT NULL,
        rack    TEXT NOT NULL,
        kind    TEXT NOT NULL, -- JSON
        PRIMARY KEY (game_id, number)
    ) STRICT, WITHOUT ROWID;
",
    "
    ALTER TABLE games ADD COLUMN moved_at INTEGER NOT NULL DEFAULT 0; -- the last move or the start
    UPDATE games SET moved_at = created_at;
",
    "
    ALTER TABLE games ADD COLUMN untimed INTEGER NOT NULL DEFAULT 0; -- games of friends

    CREATE TABLE invitations (
        code       TEXT PRIMARY KEY,
        user_id    TEXT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
        game_id    TEXT REFERENCES games (id) ON DELETE CASCADE, -- NULL until it is accepted
        created_at INTEGER NOT NULL DEFAULT (unixepoch())
    ) STRICT;
    CREATE INDEX invitations_user ON invitations (user_id);
    CREATE INDEX invitations_game ON invitations (game_id);
",
    "
    ALTER TABLE users ADD COLUMN wants_mail INTEGER NOT NULL DEFAULT 1;
    ALTER TABLE users ADD COLUMN mail_token TEXT; -- turns the e-mails off without signing in
    ALTER TABLE games ADD COLUMN reminded INTEGER; -- number of moves at the last e-mail

    CREATE TABLE subscriptions (
        endpoint TEXT PRIMARY KEY,
        user_id  TEXT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
        p256dh   TEXT NOT NULL,
        auth     TEXT NOT NULL
    ) STRICT;
    CREATE INDEX subscriptions_user ON subscriptions (user_id);

    CREATE TABLE secrets (
        name  TEXT PRIMARY KEY,
        value TEXT NOT NULL
    ) STRICT;
",
    "
    CREATE TABLE password_resets (
        token_hash BLOB PRIMARY KEY,
        user_id    TEXT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
        expires_at INTEGER NOT NULL
    ) STRICT;
",
    "
    -- who still has to be told what happened, NULL once they were
    ALTER TABLE games ADD COLUMN untold TEXT REFERENCES users (id) ON DELETE SET NULL;
    ALTER TABLE games ADD COLUMN tellings INTEGER NOT NULL DEFAULT 0; -- failed attempts
    ALTER TABLE games ADD COLUMN nudged INTEGER; -- number of moves at the reminder of a long wait
    CREATE INDEX games_untold ON games (untold);

    CREATE TABLE analyses (
        game_id  TEXT NOT NULL REFERENCES games (id) ON DELETE CASCADE,
        position INTEGER NOT NULL,
        deep     INTEGER NOT NULL,
        version  INTEGER NOT NULL, -- of the engine
        moves    TEXT NOT NULL, -- JSON
        PRIMARY KEY (game_id, position, deep)
    ) STRICT, WITHOUT ROWID;
",
    "
    CREATE TABLE leagues (
        id         TEXT PRIMARY KEY,
        name       TEXT NOT NULL,
        created_at INTEGER NOT NULL DEFAULT (unixepoch())
    ) STRICT;

    CREATE TABLE league_members (
        league_id TEXT NOT NULL REFERENCES leagues (id) ON DELETE CASCADE,
        user_id   TEXT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
        PRIMARY KEY (league_id, user_id)
    ) STRICT;
    CREATE INDEX league_members_user ON league_members (user_id);

    ALTER TABLE games ADD COLUMN league_id TEXT REFERENCES leagues (id) ON DELETE SET NULL;
    CREATE INDEX games_league ON games (league_id);
",
];

const DAY: i64 = 60 * 60 * 24;
/// How long a link for a new password works.
const RESET_SECONDS: i64 = 60 * 60;
/// Attempts to deliver a notification, one in a minute.
const TELLINGS: i64 = 30;
const SESSION_SECONDS: i64 = 400 * DAY;

#[derive(Clone, Debug, Serialize)]
pub struct User {
    pub id: String,
    pub nickname: String,
    /// Guests don't have it, see `Visitor`.
    pub email: Option<String>,
}

impl User {
    pub fn is_guest(&self) -> bool {
        self.email.is_none()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum RegisterError {
    EmailTaken,
    NicknameTaken,
}

/// A game with the data around it.
pub struct GameRecord {
    pub game: Game,
    pub nicknames: [Option<String>; 2],
    pub created_at: i64,
    /// Seconds since the last move or the start.
    pub idle: i64,
    pub league: Option<LeagueName>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LeagueName {
    pub id: String,
    pub name: String,
}

/// An invitation to a game without a time limit.
pub struct Invitation {
    /// Id of the user who sent it.
    pub from: String,
    pub nickname: String,
    /// The game, once somebody accepted.
    pub game: Option<InvitedGame>,
}

/// Somebody who is on turn and may have forgotten.
pub struct Reminder {
    pub game_id: String,
    pub moves: usize,
    pub user_id: String,
    pub email: String,
    pub token: String,
}

pub struct InvitedGame {
    pub id: String,
    pub players: [String; 2],
}

pub struct Db(Mutex<Connection>);

type Result<T> = rusqlite::Result<T>;

impl Db {
    pub fn open(path: &Path) -> Result<Self> {
        Self::prepare(Connection::open(path)?)
    }

    #[cfg(test)]
    pub fn in_memory() -> Self {
        Self::prepare(Connection::open_in_memory().unwrap()).unwrap()
    }

    fn prepare(mut connection: Connection) -> Result<Self> {
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
        connection.pragma_update(None, "foreign_keys", true)?;
        let version: usize = connection.pragma_query_value(None, "user_version", |r| r.get(0))?;
        for (index, migration) in MIGRATIONS.iter().enumerate().skip(version) {
            let tx = connection.transaction()?;
            tx.execute_batch(migration)?;
            tx.pragma_update(None, "user_version", index + 1)?;
            tx.commit()?;
        }
        Ok(Db(Mutex::new(connection)))
    }

    pub fn lock(&self) -> MutexGuard<'_, Connection> {
        // an unfinished transaction is rolled back when dropped, so the connection stays usable
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// There are only older guests now.
    #[cfg(test)]
    pub fn create_guest(&self) -> Result<User> {
        let connection = self.lock();
        loop {
            let user = User {
                id: new_id(),
                nickname: format!("Host {}", rand::random_range(10_000..1_000_000)),
                email: None,
            };
            let inserted = connection.execute(
                "INSERT INTO users (id, nickname) VALUES (?, ?) ON CONFLICT DO NOTHING",
                [&user.id, &user.nickname],
            )?;
            if inserted == 1 {
                return Ok(user);
            }
        }
    }

    /// Creates an account. A guest gets it in place of the temporary one and keeps the games.
    pub fn register(
        &self,
        guest: Option<&User>,
        nickname: &str,
        email: &str,
        password_hash: &str,
    ) -> Result<std::result::Result<User, RegisterError>> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        let id = guest.map_or_else(new_id, |guest| guest.id.clone());
        let exists = |column: &str, value: &str| {
            tx.prepare(&format!(
                "SELECT 1 FROM users WHERE {column} = ? AND id <> ?"
            ))?
            .exists([value, &id])
        };
        if exists("email", email)? {
            return Ok(Err(RegisterError::EmailTaken));
        }
        if exists("nickname", nickname)? {
            return Ok(Err(RegisterError::NicknameTaken));
        }
        tx.execute(
            "INSERT INTO users (id, nickname, email, password_hash) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (id) DO UPDATE SET nickname = ?2, email = ?3, password_hash = ?4",
            params![id, nickname, email, password_hash],
        )?;
        tx.commit()?;
        Ok(Ok(User {
            id,
            nickname: nickname.into(),
            email: Some(email.into()),
        }))
    }

    /// Gives the games of a guest to the account that they signed in to.
    pub fn adopt_games(&self, guest_id: &str, user_id: &str) -> Result<()> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        // nobody may end up playing against themselves
        tx.execute(
            "UPDATE games SET player1_id = ?2
             WHERE player1_id = ?1 AND player2_id IS NOT ?2",
            [guest_id, user_id],
        )?;
        tx.execute(
            "UPDATE games SET player2_id = ?2 WHERE player2_id = ?1 AND player1_id <> ?2",
            [guest_id, user_id],
        )?;
        tx.execute(
            "UPDATE invitations SET user_id = ?2 WHERE user_id = ?1",
            [guest_id, user_id],
        )?;
        tx.commit()
    }

    /// Returns false if somebody else has the nickname.
    pub fn rename(&self, user_id: &str, nickname: &str) -> Result<bool> {
        let renamed = self.lock().execute(
            "UPDATE OR IGNORE users SET nickname = ? WHERE id = ?",
            [nickname, user_id],
        )?;
        Ok(renamed == 1)
    }

    /// Changes the password and signs the user out everywhere else.
    pub fn change_password(&self, user_id: &str, hash: &str, session: &[u8]) -> Result<()> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        tx.execute(
            "UPDATE users SET password_hash = ? WHERE id = ?",
            [hash, user_id],
        )?;
        tx.execute(
            "DELETE FROM sessions WHERE user_id = ? AND token_hash <> ?",
            params![user_id, session],
        )?;
        tx.execute("DELETE FROM password_resets WHERE user_id = ?", [user_id])?;
        tx.commit()
    }

    /// Remembers a link for a new password.
    pub fn create_reset(&self, token_hash: &[u8], user_id: &str) -> Result<()> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        tx.execute(
            "DELETE FROM password_resets WHERE expires_at < unixepoch()",
            [],
        )?;
        tx.execute(
            "INSERT INTO password_resets (token_hash, user_id, expires_at)
             VALUES (?, ?, unixepoch() + ?)",
            params![token_hash, user_id, RESET_SECONDS],
        )?;
        tx.commit()
    }

    /// Whose link it is, if it still works. It works only once.
    pub fn use_reset(&self, token_hash: &[u8]) -> Result<Option<User>> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        let found = tx
            .query_row(
                "SELECT u.id, u.nickname, u.email
                 FROM password_resets r JOIN users u ON u.id = r.user_id
                 WHERE r.token_hash = ? AND r.expires_at >= unixepoch()",
                [token_hash],
                user,
            )
            .optional()?;
        tx.execute(
            "DELETE FROM password_resets WHERE token_hash = ?",
            [token_hash],
        )?;
        tx.commit()?;
        Ok(found)
    }

    /// Writes a copy of the whole database to a new file.
    pub fn copy_to(&self, file: &Path) -> Result<()> {
        self.lock()
            .execute("VACUUM INTO ?", [file.to_string_lossy()])?;
        Ok(())
    }

    /// The user and their password hash.
    pub fn user_by_email(&self, email: &str) -> Result<Option<(User, String)>> {
        self.lock()
            .query_row(
                "SELECT id, nickname, email, password_hash FROM users WHERE email = ?",
                [email],
                |row| Ok((user(row)?, row.get(3)?)),
            )
            .optional()
    }

    pub fn create_session(&self, token_hash: &[u8], user_id: &str) -> Result<()> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        if tx.execute("DELETE FROM sessions WHERE expires_at < unixepoch()", [])? > 0 {
            delete_lost_guests(&tx)?;
        }
        tx.execute(
            "INSERT INTO sessions (token_hash, user_id, expires_at)
             VALUES (?, ?, unixepoch() + ?)",
            params![token_hash, user_id, SESSION_SECONDS],
        )?;
        tx.commit()
    }

    /// Prolongs the session if a good part of it has passed. Returns whether it did.
    pub fn renew_session(&self, token_hash: &[u8]) -> Result<bool> {
        let renewed = self.lock().execute(
            "UPDATE sessions SET expires_at = unixepoch() + ?2
             WHERE token_hash = ?1 AND expires_at < unixepoch() + ?2 - ?3",
            params![token_hash, SESSION_SECONDS, 7 * DAY],
        )?;
        Ok(renewed == 1)
    }

    pub fn session_user(&self, token_hash: &[u8]) -> Result<Option<User>> {
        self.lock()
            .query_row(
                "SELECT u.id, u.nickname, u.email FROM sessions s JOIN users u ON u.id = s.user_id
                 WHERE s.token_hash = ? AND s.expires_at >= unixepoch()",
                [token_hash],
                user,
            )
            .optional()
    }

    pub fn delete_session(&self, token_hash: &[u8]) -> Result<()> {
        self.lock()
            .execute("DELETE FROM sessions WHERE token_hash = ?", [token_hash])?;
        Ok(())
    }

    pub fn insert_game(&self, game: &Game) -> Result<()> {
        insert_game(&self.lock(), game)
    }

    /// The code of an invitation that nobody has accepted yet.
    pub fn invite(&self, user_id: &str) -> Result<String> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        let open = tx
            .query_row(
                "SELECT code FROM invitations WHERE user_id = ? AND game_id IS NULL",
                [user_id],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(code) = open {
            return Ok(code);
        }
        let code = new_code();
        tx.execute(
            "INSERT INTO invitations (code, user_id) VALUES (?, ?)",
            [&code, user_id],
        )?;
        tx.commit()?;
        Ok(code)
    }

    pub fn invitation(&self, code: &str) -> Result<Option<Invitation>> {
        load_invitation(&self.lock(), code)
    }

    /// Starts the game and returns its id, or the reason why the user can't play it. `None` means
    /// that the invitation doesn't exist.
    pub fn accept_invitation(
        &self,
        code: &str,
        user_id: &str,
    ) -> Result<Option<std::result::Result<(String, bool), &'static str>>> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        let Some(invitation) = load_invitation(&tx, code)? else {
            return Ok(None);
        };
        if let Some(game) = invitation.game {
            let plays = game.players.iter().any(|id| id == user_id);
            return Ok(Some(
                plays.then_some((game.id, false)).ok_or("invitation_used"),
            ));
        }
        if invitation.from == user_id {
            return Ok(Some(Err("own_invitation")));
        }
        let game = Game::of_friends(new_id(), [invitation.from, user_id.into()]);
        insert_game(&tx, &game)?;
        tx.execute(
            "UPDATE invitations SET game_id = ? WHERE code = ?",
            [&game.id, code],
        )?;
        tx.commit()?;
        Ok(Some(Ok((game.id, true))))
    }

    /// The unfinished game of two friends. Starts a new one if there is none, then it returns true.
    pub fn game_of_friends(&self, players: [String; 2]) -> Result<(String, bool)> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        let running = tx
            .query_row(
                "SELECT id FROM games
                 WHERE untimed AND end IS NULL AND league_id IS NULL
                   AND (player1_id, player2_id) IN (VALUES (?1, ?2), (?2, ?1))
                 ORDER BY created_at DESC LIMIT 1",
                [&players[0], &players[1]],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = running {
            return Ok((id, false));
        }
        let game = Game::of_friends(new_id(), players);
        insert_game(&tx, &game)?;
        tx.commit()?;
        Ok((game.id, true))
    }

    pub fn game(&self, id: &str) -> Result<Option<GameRecord>> {
        let mut connection = self.lock();
        load_game(&connection.transaction()?, id)
    }

    /// Loads the game, lets `change` modify it and saves the result, all as one step. Nothing is
    /// saved when `change` fails. `None` means that the game doesn't exist. When a game of a league
    /// ends, the next one starts.
    pub fn update_game<T, E>(
        &self,
        id: &str,
        change: impl FnOnce(&mut Game) -> std::result::Result<T, E>,
    ) -> Result<Option<std::result::Result<T, E>>> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        let Some(GameRecord {
            mut game, league, ..
        }) = load_game(&tx, id)?
        else {
            return Ok(None);
        };
        let saved_moves = game.moves.len();
        let was_running = game.end.is_none();
        let output = match change(&mut game) {
            Ok(output) => output,
            Err(error) => return Ok(Some(Err(error))),
        };
        tx.execute(
            "UPDATE games SET score1 = ?, score2 = ?, rack1 = ?, rack2 = ?, bag = ?, end = ?,
                    moved_at = unixepoch()
             WHERE id = ?",
            params![
                game.scores[0],
                game.scores[1],
                game.racks[0],
                game.racks[1],
                game.bag,
                game.end.map(|end| to_json(&end)).transpose()?,
                id,
            ],
        )?;
        for (number, mv) in game.moves.iter().enumerate().skip(saved_moves) {
            tx.execute(
                "INSERT INTO moves (game_id, number, player, rack, kind) VALUES (?, ?, ?, ?, ?)",
                params![id, number, mv.player, mv.rack, to_json(&mv.kind)?],
            )?;
        }
        if let Some(league) = league
            && was_running
            && game.end.is_some()
        {
            start_games(&tx, &league.id)?;
        }
        tx.commit()?;
        Ok(Some(Ok(output)))
    }

    /// All games of the user, the newest first.
    pub fn games_of(&self, user_id: &str) -> Result<Vec<GameRecord>> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        let ids: Vec<String> = tx
            .prepare(
                "SELECT id FROM games WHERE player1_id = ?1 OR player2_id = ?1
                 ORDER BY created_at DESC, rowid DESC",
            )?
            .query_map([user_id], |row| row.get(0))?
            .collect::<Result<_>>()?;
        ids.iter()
            .filter_map(|id| load_game(&tx, id).transpose())
            .collect()
    }

    /// A random secret of this server, made at the first use.
    pub fn secret(&self, name: &str, new: impl FnOnce() -> String) -> Result<String> {
        let connection = self.lock();
        connection.execute(
            "INSERT INTO secrets (name, value) VALUES (?, ?) ON CONFLICT DO NOTHING",
            [name, &new()],
        )?;
        connection.query_row("SELECT value FROM secrets WHERE name = ?", [name], |row| {
            row.get(0)
        })
    }

    /// A browser belongs to whoever signed in to it last.
    pub fn subscribe(&self, user_id: &str, subscription: &Subscription) -> Result<()> {
        let Subscription { endpoint, keys } = subscription;
        self.lock().execute(
            "INSERT INTO subscriptions (endpoint, user_id, p256dh, auth) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (endpoint) DO UPDATE SET user_id = ?2, p256dh = ?3, auth = ?4",
            [endpoint, user_id, &keys.p256dh, &keys.auth],
        )?;
        Ok(())
    }

    pub fn unsubscribe(&self, endpoint: &str) -> Result<()> {
        self.lock()
            .execute("DELETE FROM subscriptions WHERE endpoint = ?", [endpoint])?;
        Ok(())
    }

    /// The latest browsers of the user.
    pub fn subscriptions(&self, user_id: &str) -> Result<Vec<Subscription>> {
        self.lock()
            .prepare(
                "SELECT endpoint, p256dh, auth FROM subscriptions WHERE user_id = ?
                 ORDER BY rowid DESC LIMIT 10",
            )?
            .query_map([user_id], |row| {
                Ok(Subscription {
                    endpoint: row.get(0)?,
                    keys: Keys {
                        p256dh: row.get(1)?,
                        auth: row.get(2)?,
                    },
                })
            })?
            .collect()
    }

    pub fn wants_mail(&self, user_id: &str) -> Result<bool> {
        let query = "SELECT wants_mail FROM users WHERE id = ?";
        self.lock().query_row(query, [user_id], |row| row.get(0))
    }

    pub fn set_mail(&self, user_id: &str, wants: bool) -> Result<()> {
        self.lock().execute(
            "UPDATE users SET wants_mail = ? WHERE id = ?",
            params![wants, user_id],
        )?;
        Ok(())
    }

    /// Returns false if the token isn't from any e-mail.
    pub fn stop_mail(&self, token: &str) -> Result<bool> {
        let changed = self.lock().execute(
            "UPDATE users SET wants_mail = 0 WHERE mail_token = ?",
            [token],
        )?;
        Ok(changed == 1)
    }

    /// Players on turn for at least `after` seconds who haven't got an e-mail about it. Turns older
    /// than two days are left alone, for the case that e-mails didn't work for a while.
    pub fn reminders(&self, after: i64) -> Result<Vec<Reminder>> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        let mut found: Vec<(Reminder, Option<String>)> = tx
            .prepare(
                "SELECT g.id, g.count, u.id, u.email, u.mail_token
                 FROM (
                     SELECT *, (SELECT count(*) FROM moves WHERE game_id = games.id) AS count
                     FROM games
                     WHERE end IS NULL AND player2_id IS NOT NULL
                       AND moved_at BETWEEN unixepoch() - ?2 AND unixepoch() - ?1
                 ) g
                 JOIN users u ON u.id = iif(g.count % 2 = 0, g.player1_id, g.player2_id)
                 WHERE u.wants_mail AND u.email IS NOT NULL AND g.reminded IS NOT g.count",
            )?
            .query_map([after, 2 * DAY], |row| {
                let reminder = Reminder {
                    game_id: row.get(0)?,
                    moves: row.get(1)?,
                    user_id: row.get(2)?,
                    email: row.get(3)?,
                    token: String::new(),
                };
                Ok((reminder, row.get(4)?))
            })?
            .collect::<Result<_>>()?;
        for (reminder, token) in &mut found {
            if token.is_none() {
                tx.execute(
                    "UPDATE users SET mail_token = ? WHERE id = ? AND mail_token IS NULL",
                    [&random_token(), &reminder.user_id],
                )?;
            }
            // the same user can be here several times
            let query = "SELECT mail_token FROM users WHERE id = ?";
            reminder.token = tx.query_row(query, [&reminder.user_id], |row| row.get(0))?;
        }
        tx.commit()?;
        Ok(found.into_iter().map(|(reminder, _)| reminder).collect())
    }

    pub fn mark_reminded(&self, reminder: &Reminder) -> Result<()> {
        self.lock().execute(
            "UPDATE games SET reminded = ? WHERE id = ?",
            params![reminder.moves, reminder.game_id],
        )?;
        Ok(())
    }

    /// Notes that the user should learn what happened in the game.
    pub fn must_tell(&self, game_id: &str, user_id: &str) -> Result<()> {
        self.lock().execute(
            "UPDATE games SET untold = ?, tellings = 0 WHERE id = ?",
            [user_id, game_id],
        )?;
        Ok(())
    }

    /// The user knows about the game, or another attempt to tell them failed.
    pub fn told(&self, game_id: &str, user_id: &str, success: bool) -> Result<()> {
        self.lock().execute(
            "UPDATE games SET tellings = tellings + 1, untold = iif(?3, NULL, untold)
             WHERE id = ?1 AND untold = ?2",
            params![game_id, user_id, success],
        )?;
        Ok(())
    }

    /// Games and users who weren't told about the last change. The first attempt takes a while.
    pub fn untold(&self, after: i64) -> Result<Vec<(String, String)>> {
        self.lock()
            .prepare(
                "SELECT id, untold FROM games
                 WHERE untold IS NOT NULL AND tellings < ? AND moved_at <= unixepoch() - ?",
            )?
            .query_map([TELLINGS, after], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect()
    }

    /// Friends who haven't played for so many seconds. Everybody is here once in a turn.
    pub fn nudges(&self, after: i64) -> Result<Vec<(String, String)>> {
        let mut connection = self.lock();
        let tx = connection.transaction()?;
        let found: Vec<(String, String, usize)> = tx
            .prepare(
                "SELECT id, iif(count % 2 = 0, player1_id, player2_id), count
                 FROM (
                     SELECT *, (SELECT count(*) FROM moves WHERE game_id = games.id) AS count
                     FROM games
                     WHERE end IS NULL AND untimed AND moved_at <= unixepoch() - ?
                 )
                 WHERE nudged IS NOT count",
            )?
            .query_map([after], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect::<Result<_>>()?;
        for (id, _, count) in &found {
            tx.execute(
                "UPDATE games SET nudged = ? WHERE id = ?",
                params![count, id],
            )?;
        }
        tx.commit()?;
        Ok(found.into_iter().map(|(id, user, _)| (id, user)).collect())
    }

    /// The number of games with other people where the user is on turn.
    pub fn waiting_for(&self, user_id: &str) -> Result<usize> {
        self.lock().query_row(
            "SELECT count(*) FROM games
             WHERE end IS NULL AND player2_id IS NOT NULL
               AND ?1 = iif((SELECT count(*) FROM moves WHERE game_id = games.id) % 2 = 0,
                            player1_id, player2_id)",
            [user_id],
            |row| row.get(0),
        )
    }

    /// The saved analysis of a position as JSON, if it was made by this version of the engine.
    pub fn analysis(&self, game_id: &str, position: usize, deep: bool) -> Result<Option<String>> {
        self.lock()
            .query_row(
                "SELECT moves FROM analyses
                 WHERE game_id = ? AND position = ? AND deep = ? AND version = ?",
                params![game_id, position, deep, VERSION],
                |row| row.get(0),
            )
            .optional()
    }

    /// Everything saved about a game: the position, whether it is the thorough analysis, and JSON.
    pub fn analyses(&self, game_id: &str) -> Result<Vec<(usize, bool, String)>> {
        self.lock()
            .prepare(
                "SELECT position, deep, moves FROM analyses WHERE game_id = ? AND version = ?",
            )?
            .query_map(params![game_id, VERSION], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?
            .collect()
    }

    pub fn save_analysis(
        &self,
        game_id: &str,
        position: usize,
        deep: bool,
        moves: &str,
    ) -> Result<()> {
        self.lock().execute(
            "INSERT OR REPLACE INTO analyses (game_id, position, deep, version, moves)
             VALUES (?, ?, ?, ?, ?)",
            params![game_id, position, deep, VERSION, moves],
        )?;
        Ok(())
    }

    /// The game against a random opponent that the user hasn't finished yet.
    pub fn running_online_game(&self, user_id: &str) -> Result<Option<String>> {
        self.lock()
            .query_row(
                "SELECT id FROM games
                 WHERE (player1_id = ?1 OR player2_id = ?1) AND player2_id IS NOT NULL
                   AND end IS NULL AND NOT untimed
                 ORDER BY created_at DESC LIMIT 1",
                [user_id],
                |row| row.get(0),
            )
            .optional()
    }
}

/// Nobody can get back to a guest account without a session. Games with other people stay, they
/// belong to the other player too.
fn delete_lost_guests(tx: &Transaction) -> Result<()> {
    let lost = "SELECT id FROM users u WHERE email IS NULL AND created_at < unixepoch() - 86400
                AND NOT EXISTS (SELECT 1 FROM sessions WHERE user_id = u.id)";
    tx.execute(
        &format!("DELETE FROM games WHERE player2_id IS NULL AND player1_id IN ({lost})"),
        [],
    )?;
    tx.execute(
        &format!(
            "DELETE FROM users WHERE id IN ({lost})
             AND NOT EXISTS (SELECT 1 FROM games WHERE users.id IN (player1_id, player2_id))"
        ),
        [],
    )?;
    Ok(())
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// A part of a link that nobody guesses.
pub fn new_code() -> String {
    new_id().replace('-', "")[..12].to_string()
}

fn user(row: &Row) -> Result<User> {
    Ok(User {
        id: row.get(0)?,
        nickname: row.get(1)?,
        email: row.get(2)?,
    })
}

pub fn insert_game(connection: &Connection, game: &Game) -> Result<()> {
    connection.execute(
        "INSERT INTO games
            (id, player1_id, player2_id, difficulty, untimed, score1, score2, rack1, rack2, bag,
             moved_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, unixepoch())",
        params![
            game.id,
            game.players[0],
            game.players[1],
            game.difficulty,
            game.untimed,
            game.scores[0],
            game.scores[1],
            game.racks[0],
            game.racks[1],
            game.bag,
        ],
    )?;
    Ok(())
}

fn load_invitation(connection: &Connection, code: &str) -> Result<Option<Invitation>> {
    connection
        .query_row(
            "SELECT i.user_id, u.nickname, g.id, g.player1_id, g.player2_id
             FROM invitations i
             JOIN users u ON u.id = i.user_id
             LEFT JOIN games g ON g.id = i.game_id
             WHERE i.code = ?",
            [code],
            |row| {
                let game: Option<String> = row.get(2)?;
                Ok(Invitation {
                    from: row.get(0)?,
                    nickname: row.get(1)?,
                    game: match game {
                        Some(id) => Some(InvitedGame {
                            id,
                            players: [row.get(3)?, row.get(4)?],
                        }),
                        None => None,
                    },
                })
            },
        )
        .optional()
}

fn load_game(tx: &Transaction, id: &str) -> Result<Option<GameRecord>> {
    let record = tx
        .query_row(
            "SELECT g.player1_id, g.player2_id, g.difficulty, g.score1, g.score2, g.rack1, g.rack2,
                    g.bag, g.end, g.created_at, u1.nickname, u2.nickname,
                    unixepoch() - g.moved_at, g.untimed, l.id, l.name
             FROM games g
             JOIN users u1 ON u1.id = g.player1_id
             LEFT JOIN users u2 ON u2.id = g.player2_id
             LEFT JOIN leagues l ON l.id = g.league_id
             WHERE g.id = ?",
            [id],
            |row| {
                let end: Option<String> = row.get(8)?;
                let league: Option<String> = row.get(14)?;
                Ok(GameRecord {
                    game: Game {
                        id: id.into(),
                        players: [row.get(0)?, row.get(1)?],
                        difficulty: row.get(2)?,
                        untimed: row.get(13)?,
                        scores: [row.get(3)?, row.get(4)?],
                        racks: [row.get(5)?, row.get(6)?],
                        bag: row.get(7)?,
                        moves: vec![],
                        end: end.map(|json| from_json(8, &json)).transpose()?,
                    },
                    created_at: row.get(9)?,
                    nicknames: [row.get(10)?, row.get(11)?],
                    idle: row.get(12)?,
                    league: match league {
                        Some(id) => Some(LeagueName {
                            id,
                            name: row.get(15)?,
                        }),
                        None => None,
                    },
                })
            },
        )
        .optional()?;
    let Some(mut record) = record else {
        return Ok(None);
    };
    record.game.moves = tx
        .prepare_cached("SELECT player, rack, kind FROM moves WHERE game_id = ? ORDER BY number")?
        .query_map([id], |row| {
            let kind: String = row.get(2)?;
            Ok(Move {
                player: row.get(0)?,
                rack: row.get(1)?,
                kind: from_json(2, &kind)?,
            })
        })?
        .collect::<Result<_>>()?;
    Ok(Some(record))
}

fn to_json(value: &impl Serialize) -> Result<String> {
    serde_json::to_string(value).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))
}

fn from_json<T: DeserializeOwned>(column: usize, json: &str) -> Result<T> {
    serde_json::from_str(json)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(column, Type::Text, e.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Action, MoveError};

    fn db_with_user() -> (Db, User) {
        let db = Db::in_memory();
        db.register(None, "Jan", "jan@novak.cz", "hash")
            .unwrap()
            .unwrap();
        let (user, _) = db.user_by_email("jan@novak.cz").unwrap().unwrap();
        (db, user)
    }

    #[test]
    fn guests_keep_their_games() {
        let db = Db::in_memory();
        let start = |user: &User| {
            let game = Game::new(new_id(), [Some(user.id.clone()), None], Some(0));
            db.insert_game(&game).unwrap();
        };
        let guest = db.create_guest().unwrap();
        start(&guest);
        let user = db.register(Some(&guest), "Jan", "jan@novak.cz", "hash");
        let user = user.unwrap().unwrap();
        assert_eq!(user.id, guest.id);
        assert_eq!(db.games_of(&user.id).unwrap().len(), 1);

        // signing in to an existing account
        let other = db.create_guest().unwrap();
        start(&other);
        db.adopt_games(&other.id, &user.id).unwrap();
        assert_eq!(db.games_of(&user.id).unwrap().len(), 2);

        assert!(!db.rename(&other.id, "JAN").unwrap());
        assert!(db.rename(&user.id, "jan").unwrap());
    }

    #[test]
    fn nickname_and_email_are_unique_regardless_of_case() {
        let (db, _) = db_with_user();
        let register = |nick, email| db.register(None, nick, email, "x").unwrap().map(|_| ());
        assert_eq!(
            register("Petr", "JAN@novak.cz"),
            Err(RegisterError::EmailTaken)
        );
        assert_eq!(
            register("jan", "petr@novak.cz"),
            Err(RegisterError::NicknameTaken)
        );
        assert_eq!(register("Petr", "petr@novak.cz"), Ok(()));
    }

    #[test]
    fn sessions_can_be_ended() {
        let (db, user) = db_with_user();
        db.create_session(b"token", &user.id).unwrap();
        assert_eq!(db.session_user(b"token").unwrap().unwrap().id, user.id);
        assert!(db.session_user(b"other").unwrap().is_none());
        db.delete_session(b"token").unwrap();
        assert!(db.session_user(b"token").unwrap().is_none());
    }

    #[test]
    fn sessions_are_renewed_after_a_week() {
        let (db, user) = db_with_user();
        db.create_session(b"token", &user.id).unwrap();
        assert!(!db.renew_session(b"token").unwrap());
        let age = "UPDATE sessions SET expires_at = expires_at - 86400 * 8";
        db.lock().execute(age, []).unwrap();
        assert!(db.renew_session(b"token").unwrap());
        assert!(!db.renew_session(b"token").unwrap());
        assert!(!db.renew_session(b"other").unwrap());
    }

    #[test]
    fn lost_guests_are_deleted() {
        let (db, user) = db_with_user();
        let guests: Vec<User> = (0..4).map(|_| db.create_guest().unwrap()).collect();
        let start = |players: [Option<&User>; 2]| {
            let players = players.map(|user| user.map(|user| user.id.clone()));
            db.insert_game(&Game::new(new_id(), players, None)).unwrap();
        };
        start([Some(&guests[0]), None]);
        start([Some(&guests[1]), None]);
        start([Some(&user), Some(&guests[1])]);
        start([Some(&guests[2]), None]);
        let age = "UPDATE users SET created_at = created_at - 86400 * 100 WHERE id <> ?";
        db.lock().execute(age, [&guests[3].id]).unwrap();
        for (guest, expires) in [(&guests[0], 0), (&guests[1], 0), (&guests[2], i64::MAX)] {
            let add = "INSERT INTO sessions VALUES (?, ?, ?)";
            let session = params![guest.id.as_bytes(), guest.id, expires];
            db.lock().execute(add, session).unwrap();
        }
        db.create_session(b"token", &user.id).unwrap();

        // the first is gone, the second only lost the game against the computer, the third still
        // has a session and the last one has just come
        let exists = |guest: &User| {
            let find = "SELECT 1 FROM users WHERE id = ?";
            db.lock().prepare(find).unwrap().exists([&guest.id])
        };
        let exist: Vec<bool> = guests.iter().map(|guest| exists(guest).unwrap()).collect();
        assert_eq!(exist, [false, true, true, true]);
        let games = |user: &User| db.games_of(&user.id).unwrap().len();
        assert_eq!(guests.iter().map(games).collect::<Vec<_>>(), [0, 1, 1, 0]);
        assert_eq!(games(&user), 1);
    }

    #[test]
    fn an_invitation_waits_and_leads_back_to_the_game() {
        let (db, user) = db_with_user();
        let [friend, stranger] = [db.create_guest().unwrap(), db.create_guest().unwrap()];
        let accept = |code: &str, user: &User| db.accept_invitation(code, &user.id).unwrap();
        let code = db.invite(&user.id).unwrap();
        assert_eq!(db.invite(&user.id).unwrap(), code);
        assert_eq!(accept("missing", &friend), None);
        assert_eq!(accept(&code, &user), Some(Err("own_invitation")));

        let (game, new) = accept(&code, &friend).unwrap().unwrap();
        assert!(new);
        assert_eq!(accept(&code, &friend), Some(Ok((game.clone(), false))));
        assert_eq!(accept(&code, &user), Some(Ok((game.clone(), false))));
        assert_eq!(accept(&code, &stranger), Some(Err("invitation_used")));
        assert_ne!(db.invite(&user.id).unwrap(), code);

        // it doesn't stand in the way of games with strangers
        assert!(db.game(&game).unwrap().unwrap().game.untimed);
        assert_eq!(db.running_online_game(&user.id).unwrap(), None);

        // both friends get the same rematch
        let players = || [friend.id.clone(), user.id.clone()];
        assert_eq!(
            db.game_of_friends(players()).unwrap(),
            (game.clone(), false)
        );
        db.update_game(&game, |g| g.apply(0, Action::Resign, |_| true))
            .unwrap()
            .unwrap()
            .unwrap();
        let (next, new) = db.game_of_friends(players()).unwrap();
        assert!(new);
        assert_ne!(next, game);
        let mut swapped = players();
        swapped.reverse();
        assert_eq!(db.game_of_friends(swapped).unwrap(), (next, false));
    }

    #[test]
    fn a_player_on_turn_is_reminded_once() {
        let (db, user) = db_with_user();
        let other = db.register(None, "Petr", "petr@novak.cz", "x");
        let other = other.unwrap().unwrap();
        let players = [user.id.clone(), other.id.clone()];
        let (game, _) = db.game_of_friends(players).unwrap();
        let computer = Game::new(new_id(), [Some(user.id.clone()), None], Some(0));
        db.insert_game(&computer).unwrap();
        let emails = |after| {
            let found = db.reminders(after).unwrap();
            found.into_iter().map(|r| r.email).collect::<Vec<_>>()
        };
        assert!(emails(60).is_empty()); // too early
        assert_eq!(emails(0), ["jan@novak.cz"]);
        db.mark_reminded(&db.reminders(0).unwrap()[0]).unwrap();
        assert!(emails(0).is_empty());

        db.update_game(&game, |g| g.apply(0, Action::Pass, |_| true))
            .unwrap()
            .unwrap()
            .unwrap();
        let next = db.reminders(0).unwrap();
        assert_eq!(next[0].email, "petr@novak.cz");
        assert!(!db.stop_mail("wrong").unwrap());
        assert!(db.stop_mail(&next[0].token).unwrap());
        assert!(!db.wants_mail(&other.id).unwrap());
        assert!(emails(0).is_empty());
        db.set_mail(&other.id, true).unwrap();
        assert_eq!(emails(0).len(), 1);
    }

    #[test]
    fn lost_notifications_are_sent_again_and_long_waits_reminded_once() {
        let (db, user) = db_with_user();
        let friend = db.create_guest().unwrap();
        let players = [user.id.clone(), friend.id.clone()];
        let (game, _) = db.game_of_friends(players).unwrap();
        let of_user = vec![(game.clone(), user.id.clone())];
        assert!(db.untold(0).unwrap().is_empty());
        db.must_tell(&game, &user.id).unwrap();
        assert!(db.untold(60).unwrap().is_empty()); // the first attempt is still running
        assert_eq!(db.untold(0).unwrap(), of_user);
        db.told(&game, &user.id, false).unwrap();
        assert_eq!(db.untold(0).unwrap(), of_user);
        db.told(&game, &friend.id, true).unwrap(); // about an older move
        assert_eq!(db.untold(0).unwrap(), of_user);
        db.told(&game, &user.id, true).unwrap();
        assert!(db.untold(0).unwrap().is_empty());
        db.must_tell(&game, &user.id).unwrap();
        for _ in 0..TELLINGS {
            db.told(&game, &user.id, false).unwrap();
        }
        assert!(db.untold(0).unwrap().is_empty()); // it is hopeless

        assert!(db.nudges(60).unwrap().is_empty());
        assert_eq!(db.nudges(0).unwrap(), of_user);
        assert!(db.nudges(0).unwrap().is_empty());
        let waiting = |user: &User| db.waiting_for(&user.id).unwrap();
        assert_eq!([waiting(&user), waiting(&friend)], [1, 0]);
        db.update_game(&game, |g| g.apply(0, Action::Pass, |_| true))
            .unwrap()
            .unwrap()
            .unwrap();
        assert_eq!([waiting(&user), waiting(&friend)], [0, 1]);
        assert_eq!(db.nudges(0).unwrap(), [(game, friend.id)]);
    }

    #[test]
    fn analyses_of_an_older_engine_are_forgotten() {
        let (db, user) = db_with_user();
        let game = Game::new("g".into(), [Some(user.id), None], Some(0));
        db.insert_game(&game).unwrap();
        db.save_analysis("g", 3, false, "[1]").unwrap();
        assert_eq!(db.analysis("g", 3, true).unwrap(), None);
        assert_eq!(db.analysis("g", 3, false).unwrap().unwrap(), "[1]");
        assert_eq!(db.analyses("g").unwrap(), [(3, false, "[1]".into())]);
        let age = "UPDATE analyses SET version = version - 1";
        db.lock().execute(age, []).unwrap();
        assert_eq!(db.analysis("g", 3, false).unwrap(), None);
        assert_eq!(db.analyses("g").unwrap(), []);
        db.save_analysis("g", 3, false, "[2]").unwrap();
        assert_eq!(db.analysis("g", 3, false).unwrap().unwrap(), "[2]");
    }

    #[test]
    fn games_survive_saving() {
        let (db, user) = db_with_user();
        let game = Game::new(new_id(), [Some(user.id.clone()), None], Some(1));
        db.insert_game(&game).unwrap();

        let letters: String = game.racks[0].chars().take(2).collect();
        for (player, action) in [(0, Action::Exchange { letters }), (1, Action::Pass)] {
            let saved = db.update_game(&game.id, |g| {
                g.apply(player, action, |_| true).map(|()| format!("{g:?}"))
            });
            let loaded = db.game(&game.id).unwrap().unwrap().game;
            assert_eq!(saved.unwrap().unwrap().unwrap(), format!("{loaded:?}"));
        }
        // a refused move isn't saved
        let refused = db.update_game(&game.id, |g| g.apply(1, Action::Pass, |_| true));
        assert_eq!(refused.unwrap(), Some(Err(MoveError::NotYourTurn)));
        assert_eq!(db.game(&game.id).unwrap().unwrap().game.moves.len(), 2);

        let end = db.update_game(&game.id, |g| {
            g.apply(0, Action::Resign, |_| true).map(|()| g.end)
        });
        assert_eq!(
            end.unwrap().unwrap().unwrap(),
            db.games_of(&user.id).unwrap()[0].game.end
        );
        assert!(
            db.update_game("missing", |_| Ok::<_, ()>(()))
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn a_link_for_a_new_password_works_once() {
        let db = Db::in_memory();
        let user = db
            .register(None, "Jana", "jana@example.com", "old")
            .unwrap()
            .unwrap();
        db.create_session(b"session", &user.id).unwrap();
        db.create_reset(b"first", &user.id).unwrap();
        db.create_reset(b"second", &user.id).unwrap();
        assert!(db.use_reset(b"other").unwrap().is_none());
        assert_eq!(db.use_reset(b"first").unwrap().unwrap().id, user.id);
        db.change_password(&user.id, "new", &[]).unwrap();
        // whoever knew the old password is out and the other links don't work either
        assert!(db.session_user(b"session").unwrap().is_none());
        assert!(db.use_reset(b"first").unwrap().is_none());
        assert!(db.use_reset(b"second").unwrap().is_none());

        db.create_reset(b"late", &user.id).unwrap();
        db.lock()
            .execute("UPDATE password_resets SET expires_at = 0", [])
            .unwrap();
        assert!(db.use_reset(b"late").unwrap().is_none());
    }
}
