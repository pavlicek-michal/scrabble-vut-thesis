//! Entry point of the engine: loads the dictionary and finds the best moves in a position.

use std::io;
use std::ops::Range;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::board::{Board, EMPTY, SIZE};
use crate::endgame::Endgame;
use crate::leaves::LeaveModel;
use crate::letters::{JOKER_FLAG, LETTERS, index_of};
use crate::lexicon::Lexicon;
use crate::moves::{self, Move};
use crate::outlook::Outlook;
use crate::rack::{RACK_SIZE, Rack};
use crate::rng::Rng;
use crate::simulate::Simulation;
use crate::state::{self, Action};

/// Raise it whenever the engine or the dictionary starts giving other results: analyses that were
/// saved with an older version are computed again.
pub const VERSION: u32 = 1;

/// Words and exchanges that are simulated.
const SIMULATED_WORDS: usize = 24;
const SIMULATED_EXCHANGES: usize = 4;
/// In the endgame values of moves worse than this are only estimated.
const ENDGAME_MARGIN: i32 = 12;
/// How somebody plays who doesn't look for the best word.
struct Modesty {
    /// They are content with a word for this many points, different every turn.
    points: Range<usize>,
    /// Letters that they lay at most, if there is such a word.
    letters: u8,
}
const CASUAL: Modesty = Modesty {
    points: 5..18,
    letters: 4,
};
const AMATEUR: Modesty = Modesty {
    points: 12..29,
    letters: 5,
};

/// How much effort the engine puts into choosing a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    /// A short word for a few points, like somebody who plays now and then.
    Casual,
    /// A middling word, like somebody who plays often but doesn't hunt for points.
    Amateur,
    /// The highest scoring move.
    Greedy,
    /// Points and the value of the letters left on the rack.
    Static,
    /// Simulations, and an exact search once the bag is empty.
    Deep,
}

/// What the player on turn sees.
#[derive(Clone, Debug)]
pub struct Position {
    /// Letters on the board: '.' is an empty square, a lowercase letter is a joker.
    pub board: [[char; SIZE]; SIZE],
    /// '*' is a joker.
    pub rack: String,
    /// Letters in the bag and on the opponent's rack.
    pub unseen: String,
    /// Points of the player on turn minus the opponent's.
    pub lead: i32,
    /// Turns in a row without a word before this one.
    pub scoreless: u8,
}

/// Limits of a deep search.
#[derive(Clone, Copy, Debug)]
pub struct Effort {
    pub time: Duration,
    pub threads: usize,
    /// Tries of each candidate in a simulation.
    pub tries: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    pub row: usize,
    pub col: usize,
    /// Uppercase; for a joker the letter it stands for.
    pub letter: char,
    pub joker: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    Play(Vec<Tile>),
    Exchange(String),
    Pass,
}

impl Candidate {
    /// How good it is for winning: a big lead or loss makes a few points unimportant.
    pub fn prospect(&self) -> f64 {
        const POINT: f64 = 0.0005;
        self.chance.unwrap_or_default() + POINT * self.value
    }
}

impl Choice {
    /// The order of tiles and letters doesn't matter.
    pub fn is_same(&self, other: &Choice) -> bool {
        match (self, other) {
            (Choice::Play(a), Choice::Play(b)) => {
                a.len() == b.len() && a.iter().all(|tile| b.contains(tile))
            }
            (Choice::Exchange(a), Choice::Exchange(b)) => Rack::parse(a) == Rack::parse(b),
            (Choice::Pass, Choice::Pass) => true,
            _ => false,
        }
    }
}

/// How was the value found?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// Points and the value of the letters that stay.
    Static,
    /// Average of random continuations.
    Simulation,
    /// The best play of both players was computed till the end of the game.
    Exact,
    /// The end of the game, but there wasn't time to search everything.
    Search,
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub choice: Choice,
    pub score: i32,
    /// In points. Only values found by the same method can be compared.
    pub value: f64,
    /// Chance to win from 0 to 1.
    pub chance: Option<f64>,
    /// Standard error of the difference from the best value, zero if luck plays no part.
    pub error: f64,
    pub method: Method,
    /// Letters that stay on the rack.
    pub leave: String,
}

/// The loaded dictionary and what the engine learnt. Share one.
pub struct Engine {
    lexicon: Lexicon,
    model: LeaveModel,
    outlook: Outlook,
}

/// A position in the form that searches use.
struct Table {
    board: Board,
    rack: Rack,
    unseen: Vec<u8>,
    /// Letters in the bag.
    bag: usize,
}

impl Engine {
    pub fn load(dictionary: &Path) -> io::Result<Self> {
        Ok(Self::from_words(
            std::fs::read_to_string(dictionary)?.lines(),
        ))
    }

    pub fn from_words<'a>(words: impl IntoIterator<Item = &'a str>) -> Self {
        let model = LeaveModel::from_bytes(include_bytes!("../data/leaves.bin"));
        let outlook = Outlook::from_bytes(include_bytes!("../data/outlook.bin"));
        Engine {
            lexicon: Lexicon::new(words),
            model: model.expect("data/leaves.bin is made by the train program"),
            outlook: outlook.expect("data/outlook.bin is made by the train program"),
        }
    }

    pub fn lexicon(&self) -> &Lexicon {
        &self.lexicon
    }

    pub fn contains(&self, word: &str) -> bool {
        self.lexicon.contains(word)
    }

    /// Everything that is worth considering, the best first. `played` is always included in a
    /// deep search, so that it can be compared with the best one.
    pub fn find(
        &self,
        position: &Position,
        strategy: Strategy,
        effort: Effort,
        played: Option<&Choice>,
    ) -> Vec<Candidate> {
        let deadline = Instant::now() + effort.time;
        let table = self.table(position);
        let opponent = if table.bag == 0 {
            table.unseen.iter().copied().collect::<Rack>()
        } else {
            Rack::default()
        };
        let leaves = state::leaves(&self.model, &table.rack, table.bag, opponent.points());

        let mut plays: Vec<Move> = vec![];
        moves::find(
            &self.lexicon,
            &table.board,
            &table.rack,
            &leaves,
            &mut plays,
        );
        match strategy {
            Strategy::Casual | Strategy::Amateur => {
                let modesty = if strategy == Strategy::Casual {
                    CASUAL
                } else {
                    AMATEUR
                };
                let target = modest_target(position, modesty.points);
                for play in &mut plays {
                    let joker = play.placed().any(|(_, tile)| tile & JOKER_FLAG != 0);
                    let unlikely = u8::from(play.placed > modesty.letters) + u8::from(joker);
                    let distance = (f32::from(play.score) - target).abs();
                    play.equity = -distance - 1000.0 * f32::from(unlikely);
                }
            }
            Strategy::Greedy => {
                for play in &mut plays {
                    play.equity = f32::from(play.score);
                }
            }
            Strategy::Static | Strategy::Deep => {}
        }
        // the weaker ones only look for words
        let words_only = matches!(
            strategy,
            Strategy::Casual | Strategy::Amateur | Strategy::Greedy
        );
        let mut found: Vec<(Action, f32)> = plays
            .into_iter()
            .map(|play| (Action::Play(play), play.equity))
            .collect();
        if !words_only {
            found.extend(
                state::exchanges(&table.rack, &leaves, table.bag)
                    .map(|(letters, value)| (Action::Exchange(letters), value)),
            );
        }
        if table.bag == 0 && !words_only {
            found.push((Action::Pass, -8.0 - 2.0 * table.rack.points() as f32));
        } else if found.is_empty() || matches!(played, Some(Choice::Pass)) {
            // giving up a turn can't be better than getting new letters
            let exchange = state::best_exchange(&table.rack, &leaves, table.bag);
            let value = exchange.map_or(0.0, |(_, value)| value.min(0.0));
            found.push((Action::Pass, value));
        }
        found.sort_by(|a, b| b.1.total_cmp(&a.1));

        let is_played = |action: &Action| played.is_some_and(|p| p.is_same(&choice(action)));
        if strategy != Strategy::Deep || table.bag > 0 && found.len() == 1 {
            return found
                .iter()
                .map(|(action, value)| Candidate {
                    value: f64::from(*value),
                    chance: (!words_only)
                        .then(|| self.chance_after(&table, action, position.lead, *value)),
                    ..candidate(&table, action, Method::Static)
                })
                .collect();
        }

        let mut words = 0;
        let mut exchanges = 0;
        let mut actions: Vec<Action> = found.into_iter().map(|(action, _)| action).collect();
        // the played one goes first, there it always gets a precise value
        let first = actions.iter().position(is_played);
        if let Some(first) = first {
            actions[..=first].rotate_right(1);
        }
        let keep = usize::from(first.is_some());

        if table.bag == 0 {
            let endgame = Endgame {
                lexicon: &self.lexicon,
                board: &table.board,
                racks: [table.rack, opponent],
                // the next pass ends the game
                passed: position.scoreless >= 3,
                deadline,
                threads: effort.threads,
            };
            // a limit isn't a value to show, so less interesting moves are left out
            let margin = if played.is_some() { ENDGAME_MARGIN } else { 0 };
            let (solved, complete) = endgame.solve(&actions, keep, margin);
            let mut result: Vec<Candidate> = actions
                .iter()
                .zip(solved)
                .filter(|(_, solved)| !solved.is_limit)
                .map(|(action, solved)| Candidate {
                    value: f64::from(solved.value),
                    chance: Some(match (position.lead + solved.value).signum() {
                        1 => 1.0,
                        0 => 0.5,
                        _ => 0.0,
                    }),
                    ..candidate(
                        &table,
                        action,
                        if complete {
                            Method::Exact
                        } else {
                            Method::Search
                        },
                    )
                })
                .collect();
            result.sort_by(|a, b| b.value.total_cmp(&a.value));
            return result;
        }

        let mut index = 0;
        actions.retain(|action| {
            index += 1;
            let (count, limit) = match action {
                Action::Play(_) => (&mut words, SIMULATED_WORDS),
                _ => (&mut exchanges, SIMULATED_EXCHANGES),
            };
            *count += 1;
            index <= keep || *count <= limit
        });
        let simulation = Simulation {
            lexicon: &self.lexicon,
            model: &self.model,
            outlook: &self.outlook,
            board: &table.board,
            rack: table.rack,
            unseen: &table.unseen,
            lead: position.lead,
            scoreless: position.scoreless,
            deadline,
            threads: effort.threads,
            tries: effort.tries,
        };
        let outcomes = simulation.run(&actions, keep);
        let mut result: Vec<Candidate> = actions
            .iter()
            .zip(outcomes)
            .map(|(action, outcome)| Candidate {
                value: outcome.points,
                chance: Some(outcome.chance),
                error: outcome.error,
                ..candidate(&table, action, Method::Simulation)
            })
            .collect();
        result.sort_by(|a, b| b.value.total_cmp(&a.value));
        result
    }

    /// Chance to win estimated from the lead and the value of an action.
    fn chance_after(&self, table: &Table, action: &Action, lead: i32, value: f32) -> f64 {
        let placed = match action {
            Action::Play(play) => usize::from(play.placed),
            _ => 0,
        };
        // what the opponent can't see: the bag and the rack of the player
        let unseen = table.bag + table.rack.len() - placed;
        let theirs = self.outlook.chance(-(lead as f32 + value), unseen);
        f64::from(1.0 - theirs)
    }

    fn table(&self, position: &Position) -> Table {
        let mut tiles = [EMPTY; SIZE * SIZE];
        for (square, &letter) in position.board.iter().flatten().enumerate() {
            let upper = letter.to_uppercase().next().unwrap_or(letter);
            if let Some(index) = index_of(upper) {
                tiles[square] = index | if letter.is_lowercase() { JOKER_FLAG } else { 0 };
            }
        }
        let unseen: Vec<u8> = position.unseen.chars().filter_map(index_of).collect();
        Table {
            board: Board::new(&self.lexicon, &tiles),
            rack: Rack::parse(&position.rack),
            bag: unseen.len().saturating_sub(RACK_SIZE),
            unseen,
        }
    }
}

fn candidate(table: &Table, action: &Action, method: Method) -> Candidate {
    let mut leave = table.rack;
    let mut score = 0;
    match action {
        Action::Play(play) => {
            state::take(&mut leave, play);
            score = i32::from(play.score);
        }
        Action::Exchange(letters) => letters.tiles().for_each(|tile| leave.remove(tile)),
        Action::Pass => {}
    }
    Candidate {
        choice: choice(action),
        score,
        value: 0.0,
        chance: None,
        error: 0.0,
        method,
        leave: leave.to_string(),
    }
}

fn choice(action: &Action) -> Choice {
    match action {
        Action::Play(play) => Choice::Play(
            play.placed()
                .map(|(position, tile)| {
                    let line = play.line as usize;
                    let (row, col) = if play.vertical {
                        (position, line)
                    } else {
                        (line, position)
                    };
                    Tile {
                        row,
                        col,
                        letter: LETTERS[(tile & !JOKER_FLAG) as usize],
                        joker: tile & JOKER_FLAG != 0,
                    }
                })
                .collect(),
        ),
        Action::Exchange(letters) => Choice::Exchange(letters.to_string()),
        Action::Pass => Choice::Pass,
    }
}

/// The same position always gives the same number.
fn modest_target(position: &Position, points: Range<usize>) -> f32 {
    let letters = position.rack.chars().chain(position.unseen.chars());
    let seed = letters.fold(0_u64, |seed, letter| {
        seed.wrapping_mul(31).wrapping_add(u64::from(letter))
    });
    let Range { start, end } = points;
    (start + Rng::new(seed).below(end - start)) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    const EFFORT: Effort = Effort {
        time: Duration::from_secs(20),
        threads: 2,
        tries: 120,
    };

    fn engine() -> Engine {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../dictionary/combined.dic");
        let words = std::fs::read_to_string(path).expect("the dictionary is in the repository");
        Engine::from_words(words.lines().filter(|word| word.chars().count() <= 8))
    }

    fn position(rack: &str, unseen: &str, words: &[(usize, usize, &str)]) -> Position {
        let mut board = [['.'; SIZE]; SIZE];
        for &(row, col, word) in words {
            for (i, letter) in word.chars().enumerate() {
                board[row][col + i] = letter;
            }
        }
        Position {
            board,
            rack: rack.into(),
            unseen: unseen.into(),
            lead: 0,
            scoreless: 0,
        }
    }

    const REST: &str = "AAAEEEIIOOUKLMNPRSTVDZČŘŽJBCHÍÁÉ";

    #[test]
    fn a_casual_player_is_modest() {
        let position = position("PROST*K", REST, &[(7, 5, "KOLO")]);
        let engine = engine();
        let casual = &engine.find(&position, Strategy::Casual, EFFORT, None)[0];
        let greedy = &engine.find(&position, Strategy::Greedy, EFFORT, None)[0];
        assert!(casual.score < 20 && casual.score < greedy.score);
        let Choice::Play(tiles) = &casual.choice else {
            panic!("{casual:?}");
        };
        assert!(tiles.len() <= 4 && tiles.iter().all(|tile| !tile.joker));
    }

    #[test]
    fn an_amateur_is_between_a_casual_player_and_the_best_word() {
        let engine = engine();
        let racks = ["PROST*K", "KAMENIT", "LODĚVAR", "SÍTOPEN", "VRÁNAKO"];
        let points = |strategy| -> i32 {
            let positions = racks.map(|rack| position(rack, REST, &[(7, 5, "KOLO")]));
            let best = |position| engine.find(position, strategy, EFFORT, None)[0].score;
            positions.iter().map(best).map(i32::from).sum()
        };
        assert!(points(Strategy::Casual) < points(Strategy::Amateur));
        assert!(points(Strategy::Amateur) < points(Strategy::Greedy));
    }

    #[test]
    fn exchanges_hopeless_letters() {
        let position = position("ŤŤĎĎŇŇF", REST, &[]);
        let found = engine().find(&position, Strategy::Static, EFFORT, None);
        assert!(
            matches!(found[0].choice, Choice::Exchange(_)),
            "{:?}",
            found[0]
        );
    }

    #[test]
    fn simulates_with_equal_luck_and_judges_the_played_move() {
        let engine = engine();
        let position = position("PROSTÁK", REST, &[(7, 5, "KOLO")]);
        let quick = engine.find(&position, Strategy::Static, EFFORT, None);
        let worst = &quick.last().expect("there are words").choice;
        let deep = || engine.find(&position, Strategy::Deep, EFFORT, Some(worst));
        let found = deep();
        assert!(
            found
                .iter()
                .any(|candidate| candidate.choice.is_same(worst))
        );
        assert!(!found[0].choice.is_same(worst));
        assert!(found[0].chance > found.last().and_then(|last| last.chance));
        let values = |found: &[Candidate]| found.iter().map(|c| c.value).collect::<Vec<_>>();
        assert_eq!(values(&found), values(&deep()));
    }

    #[test]
    fn passing_can_be_judged() {
        for unseen in [REST, "AEKL"] {
            let position = position("PROSTÁK", unseen, &[(7, 5, "KOLO")]);
            for strategy in [Strategy::Static, Strategy::Deep] {
                let found = engine().find(&position, strategy, EFFORT, Some(&Choice::Pass));
                let pass = found.iter().find(|c| c.choice == Choice::Pass);
                assert!(pass.is_some_and(|pass| pass.value < found[0].value));
            }
        }
    }
}
