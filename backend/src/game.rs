//! Rules of Czech Scrabble. Pure logic: no database, no network.

use std::sync::LazyLock;

use mentat::board::{LETTER_MULTIPLIER, SIZE as GRID_SIZE, WORD_MULTIPLIER};
use mentat::engine::{Position, Tile};
use mentat::letters::{COUNTS, LETTERS, VALUES, index_of};
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

pub const RACK_SIZE: usize = 7;
const BINGO_BONUS: i32 = 50;
/// The game ends after this many turns in a row without a word being played.
const MAX_SCORELESS_TURNS: usize = 4;
const CENTER: usize = GRID_SIZE / 2;
const JOKER: char = '*';

/// Index into `Game::players`, `scores` and `racks`. Player 0 starts.
pub type Player = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlacedTile {
    pub row: usize,
    pub col: usize,
    /// Uppercase; for a joker the letter it stands for.
    pub letter: char,
    pub joker: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Horizontal,
    Vertical,
}

/// What a player wants to do.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Action {
    Play { tiles: Vec<PlacedTile> },
    Exchange { letters: String },
    Pass,
    Resign,
}

/// A word laid on the board. `word` is in standard notation: "(A)" was already on the board and
/// a lowercase letter is a joker.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Play {
    pub word: String,
    pub row: usize,
    pub col: usize,
    pub direction: Direction,
    pub points: i32,
    pub tiles: Vec<PlacedTile>,
}

/// After this time without a move the opponent can claim the win.
static CLAIM_SECONDS: LazyLock<i64> = LazyLock::new(|| {
    let set = std::env::var("CLAIM_SECONDS").ok();
    set.and_then(|value| value.parse().ok()).unwrap_or(10 * 60)
});

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum MoveKind {
    Play(Play),
    Exchange {
        count: usize,
        /// Empty in games from the time when they weren't stored.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        letters: String,
    },
    Pass,
    Resign,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Move {
    pub player: Player,
    /// The rack before the move.
    pub rack: String,
    pub kind: MoveKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EndReason {
    /// Somebody used all their letters and the bag was empty.
    Finished,
    /// Nobody played a word for several turns.
    Scoreless,
    Resigned,
    /// One player left and the other one claimed the win.
    Abandoned,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct End {
    /// `None` is a draw.
    pub winner: Option<Player>,
    pub reason: EndReason,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MoveError {
    GameOver,
    NotYourTurn,
    NotOnRack,
    /// Occupied or out of bounds squares, gaps, not in one line...
    BadPlacement,
    NotConnected,
    InvalidWords(Vec<String>),
    NotEnoughInBag,
    /// The opponent still has time for a move.
    TooEarly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Letter {
    pub letter: char,
    pub joker: bool,
}

pub type Board = [[Option<Letter>; GRID_SIZE]; GRID_SIZE];

#[derive(Clone, Debug)]
pub struct Game {
    pub id: String,
    /// User ids; the second one is `None` in a game against the computer.
    pub players: [Option<String>; 2],
    /// Strength of the computer, `None` in a game of two people.
    pub difficulty: Option<u8>,
    /// Friends can take days for a move, nobody wins by waiting.
    pub untimed: bool,
    pub scores: [i32; 2],
    pub racks: [String; 2],
    /// Shuffled, letters are drawn from the end.
    pub bag: String,
    pub moves: Vec<Move>,
    pub end: Option<End>,
}

impl Game {
    pub fn new(id: String, players: [Option<String>; 2], difficulty: Option<u8>) -> Self {
        let mut bag = full_bag();
        bag.shuffle(&mut rand::rng());
        let mut game = Game {
            id,
            players,
            difficulty,
            untimed: false,
            scores: [0; 2],
            racks: [String::new(), String::new()],
            bag: bag.into_iter().collect(),
            moves: vec![],
            end: None,
        };
        game.refill(0);
        game.refill(1);
        game
    }

    /// A game of two friends without a time limit.
    pub fn of_friends(id: String, players: [String; 2]) -> Self {
        let mut game = Game::new(id, players.map(Some), None);
        game.untimed = true;
        game
    }

    pub fn turn(&self) -> Player {
        self.moves.len() % 2
    }

    pub fn player_of(&self, user_id: &str) -> Option<Player> {
        self.players
            .iter()
            .position(|p| p.as_deref() == Some(user_id))
    }

    pub fn is_computers_turn(&self) -> bool {
        self.end.is_none() && self.players[self.turn()].is_none()
    }

    /// The board after the first `moves` moves.
    pub fn board_after(&self, moves: usize) -> Board {
        let mut board = Board::default();
        for mv in self.moves.iter().take(moves) {
            if let MoveKind::Play(play) = &mv.kind {
                for tile in &play.tiles {
                    board[tile.row][tile.col] = Some(Letter {
                        letter: tile.letter,
                        joker: tile.joker,
                    });
                }
            }
        }
        board
    }

    pub fn board(&self) -> Board {
        self.board_after(self.moves.len())
    }

    /// Checks the action against the rules and performs it. An error leaves the game unchanged.
    pub fn apply(
        &mut self,
        player: Player,
        action: Action,
        is_word: impl Fn(&str) -> bool,
    ) -> Result<(), MoveError> {
        if self.end.is_some() {
            return Err(MoveError::GameOver);
        }
        // giving up is possible at any time
        if player != self.turn() && !matches!(action, Action::Resign) {
            return Err(MoveError::NotYourTurn);
        }

        let rack = self.racks[player].clone();
        let kind = match action {
            Action::Play { tiles } => {
                let used = tiles.iter().map(|t| if t.joker { JOKER } else { t.letter });
                let left = remove_letters(&rack, used).ok_or(MoveError::NotOnRack)?;
                let play = evaluate(&self.board(), &tiles, is_word)?;
                self.racks[player] = left;
                self.scores[player] += play.points;
                self.refill(player);
                MoveKind::Play(play)
            }
            Action::Exchange { letters } => {
                let count = letters.chars().count();
                if count == 0 {
                    return Err(MoveError::NotOnRack);
                }
                let left = remove_letters(&rack, letters.chars()).ok_or(MoveError::NotOnRack)?;
                if count > self.bag.chars().count() {
                    return Err(MoveError::NotEnoughInBag);
                }
                // draw first, so that the returned letters can't come straight back
                self.racks[player] = left;
                self.refill(player);
                let mut bag: Vec<char> = self.bag.chars().chain(letters.chars()).collect();
                bag.shuffle(&mut rand::rng());
                self.bag = bag.into_iter().collect();
                MoveKind::Exchange { count, letters }
            }
            Action::Pass => MoveKind::Pass,
            Action::Resign => MoveKind::Resign,
        };
        self.moves.push(Move { player, rack, kind });
        self.check_end(player);
        Ok(())
    }

    /// How long the player has to wait before claiming the win, `None` if waiting doesn't help.
    pub fn claim_in(&self, player: Player, idle: i64) -> Option<i64> {
        let waiting = self.end.is_none()
            && self.players[1].is_some()
            && !self.untimed
            && self.turn() != player;
        waiting.then(|| (*CLAIM_SECONDS - idle).max(0))
    }

    /// Ends the game when the opponent hasn't played for `idle` seconds.
    pub fn claim(&mut self, player: Player, idle: i64) -> Result<(), MoveError> {
        if self.end.is_some() {
            return Err(MoveError::GameOver);
        }
        if self.claim_in(player, idle) != Some(0) {
            return Err(MoveError::TooEarly);
        }
        self.end = Some(End {
            winner: Some(player),
            reason: EndReason::Abandoned,
        });
        Ok(())
    }

    fn refill(&mut self, player: Player) {
        while self.racks[player].chars().count() < RACK_SIZE {
            match self.bag.pop() {
                Some(letter) => self.racks[player].push(letter),
                None => break,
            }
        }
    }

    fn check_end(&mut self, player: Player) {
        let opponent = 1 - player;
        if self
            .moves
            .last()
            .is_some_and(|m| m.kind == MoveKind::Resign)
        {
            self.end = Some(End {
                winner: Some(opponent),
                reason: EndReason::Resigned,
            });
            return;
        }

        let went_out = self.racks[player].is_empty();
        let scoreless = scoreless_turns(&self.moves);
        if !went_out && scoreless < MAX_SCORELESS_TURNS {
            return;
        }

        // both lose what is left on their rack, who went out gets the opponent's letters
        let left = [rack_value(&self.racks[0]), rack_value(&self.racks[1])];
        self.scores[0] -= left[0];
        self.scores[1] -= left[1];
        if went_out {
            self.scores[player] += left[opponent];
        }
        self.end = Some(End {
            winner: match self.scores[0].cmp(&self.scores[1]) {
                std::cmp::Ordering::Greater => Some(0),
                std::cmp::Ordering::Less => Some(1),
                std::cmp::Ordering::Equal => None,
            },
            reason: if went_out {
                EndReason::Finished
            } else {
                EndReason::Scoreless
            },
        });
    }

    /// The position after `moves` moves, for the engine. It holds only what the player on turn
    /// can know: letters of the opponent are mixed with those in the bag.
    pub fn position_after(&self, moves: usize) -> Position {
        let before = &self.moves[..moves];
        // giving up is possible also on the opponent's turn
        let player = self.moves.get(moves).map_or(moves % 2, |mv| mv.player);
        let board = self.board_after(moves);
        let rack = match self.moves.get(moves) {
            Some(mv) => mv.rack.clone(),
            None => self.racks[player].clone(),
        };
        let on_board = board
            .iter()
            .flatten()
            .flatten()
            .map(|l| if l.joker { JOKER } else { l.letter });
        let all: String = full_bag().into_iter().collect();
        let unseen = remove_letters(&all, on_board.chain(rack.chars())).unwrap_or_default();
        let lead = before
            .iter()
            .map(|mv| match &mv.kind {
                MoveKind::Play(play) if mv.player == player => play.points,
                MoveKind::Play(play) => -play.points,
                _ => 0,
            })
            .sum();
        Position {
            board: engine_board(&board),
            rack,
            unseen,
            lead,
            scoreless: scoreless_turns(before) as u8,
        }
    }

    pub fn position(&self) -> Position {
        self.position_after(self.moves.len())
    }
}

/// Turns without a word at the end of the given moves.
fn scoreless_turns(moves: &[Move]) -> usize {
    let turns = moves.iter().rev();
    turns
        .take_while(|m| matches!(m.kind, MoveKind::Pass | MoveKind::Exchange { .. }))
        .count()
}

/// Checks the tiles against the rules and counts the points.
pub fn evaluate(
    board: &Board,
    tiles: &[PlacedTile],
    is_word: impl Fn(&str) -> bool,
) -> Result<Play, MoveError> {
    if tiles.is_empty() || tiles.len() > RACK_SIZE {
        return Err(MoveError::BadPlacement);
    }
    let mut after = *board;
    for tile in tiles {
        if tile.row >= GRID_SIZE || tile.col >= GRID_SIZE || !is_letter(tile.letter) {
            return Err(MoveError::BadPlacement);
        }
        let square = &mut after[tile.row][tile.col];
        if square.is_some() {
            return Err(MoveError::BadPlacement);
        }
        *square = Some(Letter {
            letter: tile.letter,
            joker: tile.joker,
        });
    }

    let first = tiles[0];
    let same_row = tiles.iter().all(|t| t.row == first.row);
    let same_col = tiles.iter().all(|t| t.col == first.col);
    let direction = match (same_row, same_col) {
        // one tile: along the longer word it makes
        (true, true) => {
            let length = |direction| line(&after, first.row, first.col, direction).len();
            if length(Direction::Vertical) > length(Direction::Horizontal) {
                Direction::Vertical
            } else {
                Direction::Horizontal
            }
        }
        (true, false) => Direction::Horizontal,
        (false, true) => Direction::Vertical,
        (false, false) => return Err(MoveError::BadPlacement),
    };

    let main = line(&after, first.row, first.col, direction);
    if !tiles.iter().all(|t| main.contains(&(t.row, t.col))) {
        return Err(MoveError::BadPlacement); // there is a gap
    }

    let is_first_move = board.iter().flatten().all(Option::is_none);
    if is_first_move {
        if !main.contains(&(CENTER, CENTER)) {
            return Err(MoveError::NotConnected);
        }
        if tiles.len() < 2 {
            return Err(MoveError::BadPlacement);
        }
    }

    let across = match direction {
        Direction::Horizontal => Direction::Vertical,
        Direction::Vertical => Direction::Horizontal,
    };
    let crosses: Vec<_> = tiles
        .iter()
        .map(|t| line(&after, t.row, t.col, across))
        .filter(|squares| squares.len() > 1)
        .collect();
    if !is_first_move && main.len() == tiles.len() && crosses.is_empty() {
        return Err(MoveError::NotConnected);
    }

    let text = |squares: &[(usize, usize)]| -> String {
        squares
            .iter()
            .filter_map(|&(row, col)| after[row][col].map(|l| l.letter))
            .collect()
    };
    let invalid: Vec<String> = std::iter::once(&main)
        .chain(&crosses)
        .map(|squares| text(squares))
        .filter(|word| !is_word(word))
        .collect();
    if !invalid.is_empty() {
        return Err(MoveError::InvalidWords(invalid));
    }

    let mut points: i32 = std::iter::once(&main)
        .chain(&crosses)
        .map(|squares| word_score(board, &after, squares))
        .sum();
    if tiles.len() == RACK_SIZE {
        points += BINGO_BONUS;
    }

    let mut word = String::new();
    let mut ordered = Vec::with_capacity(tiles.len());
    for &(row, col) in &main {
        let Some(Letter { letter, joker }) = after[row][col] else {
            continue;
        };
        if board[row][col].is_some() {
            word.push('(');
            word.push(letter);
            word.push(')');
            continue;
        }
        if joker {
            word.extend(letter.to_lowercase());
        } else {
            word.push(letter);
        }
        ordered.push(PlacedTile {
            row,
            col,
            letter,
            joker,
        });
    }

    Ok(Play {
        word,
        row: main[0].0,
        col: main[0].1,
        direction,
        points,
        tiles: ordered,
    })
}

/// Squares of the whole word that goes through the given square.
fn line(board: &Board, row: usize, col: usize, direction: Direction) -> Vec<(usize, usize)> {
    let at = |i: usize| match direction {
        Direction::Horizontal => (row, i),
        Direction::Vertical => (i, col),
    };
    let occupied = |i: usize| {
        let (row, col) = at(i);
        board[row][col].is_some()
    };
    let position = match direction {
        Direction::Horizontal => col,
        Direction::Vertical => row,
    };
    let mut start = position;
    while start > 0 && occupied(start - 1) {
        start -= 1;
    }
    let mut end = position;
    while end + 1 < GRID_SIZE && occupied(end + 1) {
        end += 1;
    }
    (start..=end).map(at).collect()
}

fn word_score(before: &Board, after: &Board, squares: &[(usize, usize)]) -> i32 {
    let mut score = 0;
    let mut multiplier = 1;
    for &(row, col) in squares {
        let Some(tile) = after[row][col] else {
            continue;
        };
        let value = if tile.joker {
            0
        } else {
            letter_value(tile.letter)
        };
        // bonus squares count only for the newly placed letters
        let square = row * GRID_SIZE + col;
        let mut letter_multiplier = 1;
        if before[row][col].is_none() {
            letter_multiplier = i32::from(LETTER_MULTIPLIER[square]);
            multiplier *= i32::from(WORD_MULTIPLIER[square]);
        }
        score += value * letter_multiplier;
    }
    score * multiplier
}

/// Converts a move found by the engine.
pub fn placed_tiles(tiles: &[Tile]) -> Vec<PlacedTile> {
    let convert = |tile: &Tile| PlacedTile {
        row: tile.row,
        col: tile.col,
        letter: tile.letter,
        joker: tile.joker,
    };
    tiles.iter().map(convert).collect()
}

/// Sorts letters by the Czech alphabet, jokers last.
pub fn sort_letters(letters: &str) -> String {
    const ALPHABET: &str = "AÁBCČDĎEÉĚFGHIÍJKLMNŇOÓPQRŘSŠTŤUÚŮVWXYÝZŽ*";
    let mut sorted: Vec<char> = letters.chars().collect();
    sorted.sort_by_key(|&letter| ALPHABET.chars().position(|c| c == letter));
    sorted.into_iter().collect()
}

fn engine_board(board: &Board) -> [[char; GRID_SIZE]; GRID_SIZE] {
    board.map(|row| {
        row.map(|square| match square {
            None => '.',
            Some(l) if l.joker => l.letter.to_lowercase().next().unwrap_or(l.letter),
            Some(l) => l.letter,
        })
    })
}

fn full_bag() -> Vec<char> {
    LETTERS
        .iter()
        .zip(COUNTS)
        .flat_map(|(&letter, count)| std::iter::repeat_n(letter, count.into()))
        .collect()
}

fn is_letter(letter: char) -> bool {
    letter != JOKER && index_of(letter).is_some()
}

fn letter_value(letter: char) -> i32 {
    index_of(letter).map_or(0, |index| VALUES[index as usize].into())
}

fn rack_value(rack: &str) -> i32 {
    rack.chars().map(letter_value).sum()
}

/// `None` if some of the letters are missing.
fn remove_letters(from: &str, letters: impl Iterator<Item = char>) -> Option<String> {
    let mut left: Vec<char> = from.chars().collect();
    for letter in letters {
        let index = left.iter().position(|&l| l == letter)?;
        left.remove(index);
    }
    Some(left.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use mentat::engine::{Choice, Effort, Engine, Strategy};
    use std::time::Duration;

    fn tiles(word: &str, row: usize, col: usize, direction: Direction) -> Vec<PlacedTile> {
        word.chars()
            .enumerate()
            .filter(|(_, letter)| *letter != '.')
            .map(|(i, letter)| PlacedTile {
                row: if direction == Direction::Vertical {
                    row + i
                } else {
                    row
                },
                col: if direction == Direction::Horizontal {
                    col + i
                } else {
                    col
                },
                letter: upper(letter),
                joker: letter.is_lowercase(),
            })
            .collect()
    }

    fn upper(letter: char) -> char {
        letter.to_uppercase().next().unwrap_or(letter)
    }

    fn play(tiles: Vec<PlacedTile>) -> Action {
        Action::Play { tiles }
    }

    fn any_word(_: &str) -> bool {
        true
    }

    /// A game where both players hold the given letters and the bag is known.
    fn game(racks: [&str; 2], bag: &str) -> Game {
        let mut game = Game::new("g".into(), [Some("a".into()), Some("b".into())], None);
        game.racks = racks.map(String::from);
        game.bag = bag.into();
        game
    }

    fn letter_count(game: &Game) -> usize {
        let on_board = game.board().iter().flatten().flatten().count();
        on_board
            + (game.bag.clone() + &game.racks[0] + &game.racks[1])
                .chars()
                .count()
    }

    use Direction::{Horizontal, Vertical};

    #[test]
    fn new_game_deals_seven_letters_from_a_bag_of_hundred() {
        let game = Game::new("g".into(), [Some("a".into()), None], Some(1));
        assert_eq!(game.racks.clone().map(|r| r.chars().count()), [7, 7]);
        assert_eq!(game.bag.chars().count(), 86);
    }

    #[test]
    fn scores_the_first_move() {
        let board = Board::default();
        // P1 I1 T1 É3 = 6, doubled by the centre square
        let result = evaluate(&board, &tiles("PITÉ", 7, 6, Horizontal), any_word).unwrap();
        assert_eq!((result.points, result.word.as_str()), (12, "PITÉ"));
        // a joker is worth nothing
        let result = evaluate(&board, &tiles("PITé", 7, 6, Horizontal), any_word).unwrap();
        assert_eq!((result.points, result.word.as_str()), (6, "PITé"));
    }

    #[test]
    fn seven_letters_get_a_bonus() {
        let board = Board::default();
        let result = evaluate(&board, &tiles("AAAAAAA", 7, 4, Horizontal), any_word).unwrap();
        assert_eq!(result.points, 7 * 2 + 50);
    }

    #[test]
    fn scores_crossing_words_without_reusing_bonuses() {
        let mut game = game(["PITÉAAA", "SAAAAAA"], "");
        game.apply(0, play(tiles("PITÉ", 7, 6, Horizontal)), any_word)
            .unwrap();
        game.apply(1, play(tiles("SA", 8, 5, Horizontal)), any_word)
            .unwrap();
        // SA: S1 + A1*2 (double letter) = 3, PA: P1 + A1*2 = 3
        assert_eq!(game.scores[1], 6);
    }

    #[test]
    fn notation_marks_letters_already_on_the_board() {
        let mut game = game(["PITÉAAA", "SAAAAAA"], "");
        game.apply(0, play(tiles("PITÉ", 7, 6, Horizontal)), any_word)
            .unwrap();
        game.apply(1, play(tiles("S.A", 6, 7, Vertical)), any_word)
            .unwrap();
        let MoveKind::Play(last) = &game.moves[1].kind else {
            panic!()
        };
        assert_eq!(last.word, "S(I)A");
        assert_eq!((last.row, last.col, last.direction), (6, 7, Vertical));
    }

    #[test]
    fn rejects_illegal_placements() {
        let empty = Board::default();
        let check = |board: &Board, t: Vec<PlacedTile>| evaluate(board, &t, any_word).unwrap_err();
        assert_eq!(check(&empty, vec![]), MoveError::BadPlacement);
        assert_eq!(
            check(&empty, tiles("A", 7, 7, Horizontal)),
            MoveError::BadPlacement
        );
        assert_eq!(
            check(&empty, tiles("AA", 0, 0, Horizontal)),
            MoveError::NotConnected
        );
        assert_eq!(
            check(&empty, tiles("A.A", 7, 6, Horizontal)),
            MoveError::BadPlacement
        );
        assert_eq!(
            check(&empty, tiles("AA", 7, 14, Horizontal)),
            MoveError::BadPlacement
        );
        assert_eq!(
            check(&empty, tiles("A?", 7, 7, Horizontal)),
            MoveError::BadPlacement
        );

        let mut game = game(["PITÉAAA", "SAAAAAA"], "");
        game.apply(0, play(tiles("PITÉ", 7, 6, Horizontal)), any_word)
            .unwrap();
        let board = game.board();
        assert_eq!(
            check(&board, tiles("AA", 0, 0, Horizontal)),
            MoveError::NotConnected
        );
        assert_eq!(
            check(&board, tiles("AA", 7, 9, Horizontal)),
            MoveError::BadPlacement
        );
        let mut corner = tiles("A", 8, 6, Horizontal);
        corner.extend(tiles("A", 9, 7, Horizontal));
        assert_eq!(check(&board, corner), MoveError::BadPlacement);
    }

    #[test]
    fn rejected_move_changes_nothing() {
        let mut game = game(["PITÉAAA", "SAAAAAA"], "BCD");
        let before = format!("{game:?}");
        let only = |word: &str| word == "PITÍ";
        assert_eq!(
            game.apply(0, play(tiles("PITÉ", 7, 6, Horizontal)), only),
            Err(MoveError::InvalidWords(vec!["PITÉ".into()]))
        );
        assert_eq!(
            game.apply(0, play(tiles("PES", 7, 6, Horizontal)), any_word),
            Err(MoveError::NotOnRack)
        );
        assert_eq!(
            game.apply(0, play(tiles("PIt", 7, 6, Horizontal)), any_word),
            Err(MoveError::NotOnRack)
        );
        assert_eq!(
            game.apply(1, Action::Pass, any_word),
            Err(MoveError::NotYourTurn)
        );
        let exchange = |letters: &str| Action::Exchange {
            letters: letters.into(),
        };
        assert_eq!(
            game.apply(0, exchange("Z"), any_word),
            Err(MoveError::NotOnRack)
        );
        assert_eq!(
            game.apply(0, exchange(""), any_word),
            Err(MoveError::NotOnRack)
        );
        assert_eq!(
            game.apply(0, exchange("PITÉ"), any_word),
            Err(MoveError::NotEnoughInBag)
        );
        assert_eq!(format!("{game:?}"), before);
    }

    #[test]
    fn exchange_returns_letters_to_the_bag() {
        let mut game = Game::new("g".into(), [Some("a".into()), None], Some(1));
        let letters: String = game.racks[0].chars().take(3).collect();
        game.apply(0, Action::Exchange { letters }, any_word)
            .unwrap();
        assert_eq!(letter_count(&game), 100);
        assert_eq!(game.racks[0].chars().count(), 7);
        assert_eq!(game.bag.chars().count(), 86);
    }

    #[test]
    fn the_engine_sees_only_what_the_player_can_know() {
        let mut game = game(["PITÉAAA", "SAAAAAA"], "BCDEFGHI");
        game.apply(0, play(tiles("PITÉ", 7, 6, Horizontal)), any_word)
            .unwrap();
        let exchange = Action::Exchange {
            letters: "S".into(),
        };
        game.apply(1, exchange, any_word).unwrap();

        let second = game.position_after(1);
        assert_eq!(second.rack, "SAAAAAA");
        assert_eq!((second.lead, second.scoreless), (-12, 0));
        assert!(second.board[7][6] == 'P' && second.board[7][9] == 'É');
        let third = game.position();
        assert_eq!((third.lead, third.scoreless), (12, 1));
        // 100 without the board and the rack, always in the same order
        assert_eq!(game.position_after(0).unseen.chars().count(), 93);
        let mut other = game.clone();
        other.racks[1] = other.racks[1].chars().rev().collect();
        assert_eq!(other.position().unseen, third.unseen);
    }

    #[test]
    fn going_out_takes_the_opponents_letters() {
        let mut game = game(["AA", "XB"], "");
        game.apply(0, play(tiles("AA", 7, 7, Horizontal)), any_word)
            .unwrap();
        // AA doubled = 4, X10 + B3 move from one player to the other
        assert_eq!(game.scores, [4 + 13, -13]);
        let end = End {
            winner: Some(0),
            reason: EndReason::Finished,
        };
        assert_eq!(game.end, Some(end));
        assert_eq!(
            game.apply(1, Action::Pass, any_word),
            Err(MoveError::GameOver)
        );
    }

    #[test]
    fn four_scoreless_turns_end_the_game() {
        let mut game = game(["AAAAAAA", "XAAAAAA"], "BBBB");
        for turn in 0..3 {
            game.apply(turn % 2, Action::Pass, any_word).unwrap();
        }
        assert_eq!(game.end, None);
        game.apply(1, Action::Pass, any_word).unwrap();
        assert_eq!(game.scores, [-7, -16]);
        let end = End {
            winner: Some(0),
            reason: EndReason::Scoreless,
        };
        assert_eq!(game.end, Some(end));
    }

    #[test]
    fn resigning_loses_even_out_of_turn() {
        let mut game = game(["AAAAAAA", "XAAAAAA"], "BBBB");
        game.apply(1, Action::Resign, any_word).unwrap();
        assert_eq!(game.end.unwrap().winner, Some(0));
    }

    /// The engine plays whole games against itself. The rules here must accept every move that
    /// the engine generates and agree on its score.
    #[test]
    fn agrees_with_the_engine() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../dictionary/combined.dic");
        let words = std::fs::read_to_string(path).unwrap();
        let engine = Engine::from_words(words.lines().step_by(12));

        let effort = Effort {
            time: Duration::ZERO,
            threads: 1,
            tries: 1,
        };
        let mut compared = 0;
        // racks without any word can end a game early
        for strategy in [
            Strategy::Casual,
            Strategy::Amateur,
            Strategy::Greedy,
            Strategy::Static,
            Strategy::Deep,
        ]
        .iter()
        .cycle()
        {
            let mut game = Game::new("g".into(), [None, None], Some(0));
            while game.end.is_none() {
                let found = engine.find(&game.position(), *strategy, effort, None);
                for candidate in &found {
                    let Choice::Play(tiles) = &candidate.choice else {
                        continue;
                    };
                    compared += 1;
                    let result =
                        evaluate(&game.board(), &placed_tiles(tiles), |w| engine.contains(w));
                    let score = result.as_ref().map(|p| p.points);
                    assert_eq!(score, Ok(candidate.score), "{candidate:?} {result:?}");
                }
                let action = match &found[0].choice {
                    Choice::Play(tiles) => play(placed_tiles(tiles)),
                    Choice::Exchange(letters) => Action::Exchange {
                        letters: letters.clone(),
                    },
                    Choice::Pass => Action::Pass,
                };
                game.apply(game.turn(), action, |w| engine.contains(w))
                    .unwrap();
                assert_eq!(letter_count(&game), 100);
            }
            if compared > 20_000 {
                break;
            }
        }
    }

    #[test]
    fn a_game_left_by_the_opponent_can_be_claimed() {
        let players = || [Some("a".to_string()), Some("b".to_string())];
        let mut game = Game::new("g".into(), players(), None);
        assert_eq!(game.claim_in(0, 9999), None); // on turn
        assert_eq!(game.claim(0, 9999), Err(MoveError::TooEarly));
        assert_eq!(game.claim_in(1, 590), Some(10));
        assert_eq!(game.claim(1, 590), Err(MoveError::TooEarly));
        game.claim(1, 600).unwrap();
        assert_eq!(game.end.unwrap().winner, Some(1));
        assert_eq!(game.claim(1, 600), Err(MoveError::GameOver));

        let mut computer = Game::new("g".into(), [Some("a".into()), None], Some(2));
        computer.apply(0, Action::Pass, |_| true).unwrap();
        assert_eq!(computer.claim_in(0, 9999), None);

        let year = 60 * 60 * 24 * 365;
        let mut friends = Game::of_friends("g".into(), ["a".into(), "b".into()]);
        assert_eq!(friends.claim_in(1, year), None);
        assert_eq!(friends.claim(1, year), Err(MoveError::TooEarly));
    }
}
