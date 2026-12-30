//! The end of the game: the bag is empty, so the opponent's letters are known and the best play
//! can be computed. Alpha-beta search, one move deeper each time until everything is searched
//! or the time runs out.

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;

use crate::board::{Board, SIZE};
use crate::leaves::RackLeaves;
use crate::letters::{JOKER, JOKER_FLAG, NUM_LETTERS, tile_value};
use crate::lexicon::Lexicon;
use crate::moves::{self, Move};
use crate::rack::{RACK_SIZE, Rack};
use crate::rng::Rng;
use crate::state::{self, Action};

const INFINITY: i32 = 10_000;
/// Nobody makes more moves than there are letters, with a pass between them.
const MAX_DEPTH: usize = 28;

/// How good an action is for the player on turn.
#[derive(Clone, Copy, Debug)]
pub struct Solved {
    /// Points gained till the end of the game minus the opponent's.
    pub value: i32,
    /// The action isn't better than this, but it can be worse. Computed only for actions far
    /// behind the best one.
    pub is_limit: bool,
}

pub struct Endgame<'a> {
    pub lexicon: &'a Lexicon,
    pub board: &'a Board,
    /// The player on turn and the opponent.
    pub racks: [Rack; 2],
    /// Will the next pass end the game?
    pub passed: bool,
    pub deadline: Instant,
    pub threads: usize,
}

impl Endgame<'_> {
    /// Values of the actions. Those that lose at most `margin` points against the best one, and
    /// the first `exact` ones, get their exact value. True when everything was searched.
    pub fn solve(&self, actions: &[Action], exact: usize, margin: i32) -> (Vec<Solved>, bool) {
        let unknown = Solved {
            value: -INFINITY,
            is_limit: true,
        };
        let mut results = vec![unknown; actions.len()];
        let mut order: Vec<usize> = (0..actions.len()).collect();
        let shared = Shared::new(self);
        let lists: [Vec<Playable>; 2] = std::array::from_fn(|player| {
            let mut list = vec![];
            shared.find(player, self.board, &self.racks[player], None, &mut list);
            list
        });
        let root = Node {
            board: self.board,
            racks: self.racks,
            passed: self.passed,
            player: 0,
            key: 0,
            known: [0, 1].map(|player| Known {
                board: self.board,
                list: &lists[player],
            }),
        };

        for depth in 0..=MAX_DEPTH {
            let best = AtomicI32::new(-INFINITY);
            let next = AtomicUsize::new(0);
            let incomplete = AtomicBool::new(false);
            let work = || {
                let mut found = vec![];
                let mut worker = Worker {
                    shared: &shared,
                    nodes: 0,
                    // something has to be returned even without any time
                    can_stop: depth > 0,
                    incomplete: false,
                    lists: vec![],
                };
                while let Some(&index) = order.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let floor = if index < exact {
                        -INFINITY
                    } else {
                        (best.load(Ordering::Relaxed) - margin - 1).max(-INFINITY)
                    };
                    let value = match &actions[index] {
                        Action::Play(play) => worker.play(&root, play, floor, INFINITY, depth),
                        _ => worker.pass(&root, floor, INFINITY, depth),
                    };
                    if shared.stopped.load(Ordering::Relaxed) {
                        break;
                    }
                    best.fetch_max(value, Ordering::Relaxed);
                    let is_limit = value <= floor;
                    found.push((index, Solved { value, is_limit }));
                }
                incomplete.fetch_or(worker.incomplete, Ordering::Relaxed);
                found
            };
            let found: Vec<(usize, Solved)> = std::thread::scope(|scope| {
                let count = self.threads.clamp(1, actions.len().max(1));
                let threads: Vec<_> = (0..count).map(|_| scope.spawn(work)).collect();
                let results = threads.into_iter().map(|thread| thread.join());
                results.flat_map(|found| found.expect("no panic")).collect()
            });
            if shared.stopped.load(Ordering::Relaxed) {
                return (results, false);
            }
            for (index, solved) in found {
                results[index] = solved;
            }
            if !incomplete.into_inner() {
                return (results, true);
            }
            order.sort_by_key(|&index| -results[index].value);
        }
        (results, false)
    }
}

/// A word that a player could lay in some position before.
#[derive(Clone, Copy)]
struct Playable {
    play: Move,
    /// Used letters: four bits with a count for each different letter of the player.
    uses: u32,
    /// Their points.
    points: i16,
    /// The better, the sooner it is tried.
    order: i16,
}

/// Highest bits of the counts.
const HIGH: u32 = 0x8888_8888;

/// What the player could lay on a previous board. Laying tiles changes only a few lines, words in
/// the others don't have to be searched for again.
#[derive(Clone, Copy)]
struct Known<'b> {
    board: &'b Board,
    list: &'b [Playable],
}

/// A position in the search.
struct Node<'b> {
    board: &'b Board,
    /// The first one belongs to the player on turn.
    racks: [Rack; 2],
    /// Has the previous player passed?
    passed: bool,
    /// Which of the two players is on turn.
    player: usize,
    /// Hash of the tiles laid since the root and of who laid them. It determines the racks too.
    key: u64,
    /// For the player on turn and the opponent.
    known: [Known<'b>; 2],
}

/// What all threads use.
struct Shared<'a> {
    lexicon: &'a Lexicon,
    deadline: Instant,
    stopped: AtomicBool,
    table: Table,
    tile_keys: Vec<[u64; 256]>,
    turn_key: u64,
    passed_key: u64,
    /// Shift of the count of each letter in `Playable::uses`, for both players.
    shifts: [[u8; NUM_LETTERS]; 2],
}

impl<'a> Shared<'a> {
    fn new(endgame: &Endgame<'a>) -> Self {
        let mut rng = Rng::new(1);
        let tile_keys = (0..SIZE * SIZE)
            .map(|_| std::array::from_fn(|_| rng.number()))
            .collect();
        Shared {
            lexicon: endgame.lexicon,
            deadline: endgame.deadline,
            stopped: AtomicBool::new(false),
            table: Table::new(),
            tile_keys,
            turn_key: rng.number(),
            passed_key: rng.number(),
            shifts: endgame.racks.map(|rack| {
                let mut shifts = [0; NUM_LETTERS];
                for (index, (letter, _)) in rack.different().enumerate() {
                    shifts[letter as usize] = 4 * index as u8;
                }
                shifts
            }),
        }
    }

    fn uses(&self, player: usize, play: &Move) -> u32 {
        play.placed()
            .map(|(_, tile)| if tile & JOKER_FLAG != 0 { JOKER } else { tile })
            .map(|letter| 1 << self.shifts[player][letter as usize])
            .sum()
    }

    fn counts(&self, player: usize, rack: &Rack) -> u32 {
        rack.different()
            .map(|(letter, count)| u32::from(count) << self.shifts[player][letter as usize])
            .sum()
    }

    /// Fills the list with everything that can be laid.
    fn find(
        &self,
        player: usize,
        board: &Board,
        rack: &Rack,
        known: Option<Known>,
        list: &mut Vec<Playable>,
    ) {
        let mut changed = [[true; SIZE]; 2];
        if let Some(known) = known {
            changed = changed_lines(board, known.board);
            let counts = self.counts(player, rack) | HIGH;
            list.extend(known.list.iter().filter(|option| {
                !changed[usize::from(option.play.vertical)][option.play.line as usize]
                    && (counts - option.uses) & HIGH == HIGH
            }));
        }
        let mut sink = OptionSink {
            shared: self,
            player,
            list,
        };
        let leaves = RackLeaves::zero(rack);
        each_changed(&changed, |place| {
            moves::find_in_line(self.lexicon, board, place, rack, &leaves, &mut sink);
        });
    }
}

struct OptionSink<'s, 'a> {
    shared: &'s Shared<'a>,
    player: usize,
    list: &'s mut Vec<Playable>,
}

impl moves::Sink for OptionSink<'_, '_> {
    fn threshold(&self) -> f32 {
        f32::NEG_INFINITY
    }
    fn add(&mut self, play: Move) {
        self.list.push(Playable {
            uses: self.shared.uses(self.player, &play),
            points: play.placed().map(|(_, tile)| tile_value(tile) as i16).sum(),
            order: 0,
            play,
        });
    }
}

fn changed_lines(board: &Board, before: &Board) -> [[bool; SIZE]; 2] {
    std::array::from_fn(|direction| {
        std::array::from_fn(|line| board.differs(before, direction, line))
    })
}

fn each_changed(changed: &[[bool; SIZE]; 2], mut f: impl FnMut((usize, usize))) {
    for (direction, lines) in changed.iter().enumerate() {
        for (line, _) in lines.iter().enumerate().filter(|(_, changed)| **changed) {
            f((direction, line));
        }
    }
}

struct Worker<'s, 'a> {
    shared: &'s Shared<'a>,
    nodes: u32,
    can_stop: bool,
    /// Was something only estimated?
    incomplete: bool,
    /// Lists to use again.
    lists: Vec<Vec<Playable>>,
}

impl Worker<'_, '_> {
    fn key_after(&self, node: &Node, play: &Move) -> u64 {
        play.placed().fold(node.key, |key, (position, tile)| {
            let square = if play.vertical {
                position * SIZE + play.line as usize
            } else {
                play.line as usize * SIZE + position
            };
            let tile_key = self.shared.tile_keys[square][tile as usize];
            key ^ tile_key.rotate_left(32 * node.player as u32)
        })
    }

    fn play(&mut self, node: &Node, play: &Move, alpha: i32, beta: i32, depth: usize) -> i32 {
        let score = i32::from(play.score);
        let mut rack = node.racks[0];
        state::take(&mut rack, play);
        if rack.is_empty() {
            // the opponent loses the letters and the player gets them
            return score + 2 * node.racks[1].points();
        }
        let mut board = node.board.clone();
        board.play(self.shared.lexicon, play);
        let next = Node {
            board: &board,
            racks: [node.racks[1], rack],
            passed: false,
            player: 1 - node.player,
            key: self.key_after(node, play),
            known: [node.known[1], node.known[0]],
        };
        score - self.search(&next, score - beta, score - alpha, depth)
    }

    fn pass(&mut self, node: &Node, alpha: i32, beta: i32, depth: usize) -> i32 {
        if node.passed {
            return node.racks[1].points() - node.racks[0].points();
        }
        let next = Node {
            board: node.board,
            racks: [node.racks[1], node.racks[0]],
            passed: true,
            player: 1 - node.player,
            key: node.key,
            known: [node.known[1], node.known[0]],
        };
        -self.search(&next, -beta, -alpha, depth)
    }

    fn is_stopped(&mut self) -> bool {
        self.nodes += 1;
        if self.can_stop && self.nodes.is_multiple_of(32) && Instant::now() >= self.shared.deadline
        {
            self.shared.stopped.store(true, Ordering::Relaxed);
        }
        self.shared.stopped.load(Ordering::Relaxed)
    }

    fn search(&mut self, node: &Node, mut alpha: i32, beta: i32, depth: usize) -> i32 {
        if self.is_stopped() {
            return 0;
        }
        let mut key = node.key;
        if node.player == 1 {
            key ^= self.shared.turn_key;
        }
        if node.passed {
            key ^= self.shared.passed_key;
        }
        let entry = self.shared.table.get(key);
        if let Some(entry) = entry
            && (entry.complete || entry.depth == depth as u8)
        {
            let value = i32::from(entry.value);
            let usable = match entry.bound {
                Bound::Exact => true,
                Bound::Lower => value >= beta,
                Bound::Upper => value <= alpha,
            };
            if usable {
                self.incomplete |= !entry.complete;
                return value;
            }
        }

        let before = std::mem::replace(&mut self.incomplete, false);
        let (value, bound, best) = if depth == 0 {
            (self.play_out(node), Bound::Exact, 0)
        } else {
            let first_alpha = alpha;
            let mut list = self.lists.pop().unwrap_or_default();
            list.clear();
            self.options(node, entry.map_or(0, |entry| entry.best), &mut list);
            let searched = Node {
                known: [
                    Known {
                        board: node.board,
                        list: &list,
                    },
                    node.known[1],
                ],
                ..*node
            };
            let mut value = -INFINITY;
            let mut best = 0;
            // passing is the last option
            for option in list.iter().map(Some).chain([None]) {
                let mut result = -INFINITY;
                // the others are first only checked whether they are better at all
                let is_first = value == -INFINITY;
                if !is_first && beta - alpha > 1 {
                    result = self.option(&searched, option, alpha, alpha + 1, depth - 1);
                }
                if is_first || beta - alpha <= 1 || result > alpha && result < beta {
                    result = self.option(&searched, option, alpha, beta, depth - 1);
                }
                if result > value {
                    value = result;
                    best = option.map_or(0, |option| identity(&option.play));
                }
                alpha = alpha.max(value);
                if alpha >= beta || self.shared.stopped.load(Ordering::Relaxed) {
                    break;
                }
            }
            self.lists.push(list);
            let bound = if value >= beta {
                Bound::Lower
            } else if value <= first_alpha {
                Bound::Upper
            } else {
                Bound::Exact
            };
            (value, bound, best)
        };

        if !self.shared.stopped.load(Ordering::Relaxed) {
            self.shared.table.set(
                key,
                Entry {
                    value: value as i16,
                    depth: depth as u8,
                    bound,
                    complete: !self.incomplete,
                    best,
                },
            );
        }
        self.incomplete |= before;
        value
    }

    fn option(
        &mut self,
        node: &Node,
        option: Option<&Playable>,
        alpha: i32,
        beta: i32,
        depth: usize,
    ) -> i32 {
        match option {
            Some(option) => self.play(node, &option.play, alpha, beta, depth),
            None => self.pass(node, alpha, beta, depth),
        }
    }

    /// Everything that can be laid, the most promising first.
    fn options(&self, node: &Node, best: u32, list: &mut Vec<Playable>) {
        let rack = &node.racks[0];
        let known = Some(node.known[0]);
        self.shared.find(node.player, node.board, rack, known, list);
        let (letters, points) = (rack.len(), rack.points());
        let opponent = node.racks[1].points();
        for option in list.iter_mut() {
            option.order = if best != 0 && identity(&option.play) == best {
                i16::MAX
            } else {
                let is_last = option.play.placed as usize == letters;
                let left = points - i32::from(option.points);
                option.play.score + burden(is_last, left, opponent) as i16
            };
        }
        list.sort_unstable_by_key(|option| -option.order);
    }

    /// Estimate: both take the best looking move till the end.
    fn play_out(&mut self, node: &Node) -> i32 {
        let mut board = node.board.clone();
        let mut racks = node.racks;
        let mut known = node.known;
        let mut player = node.player;
        let mut passed = node.passed;
        let mut total = 0;
        let mut sign = 1;
        loop {
            match self.best(player, &board, &racks, known[0]) {
                Some(play) => {
                    // another move could have been better
                    self.incomplete = true;
                    total += sign * i32::from(play.score);
                    state::take(&mut racks[0], &play);
                    if racks[0].is_empty() {
                        return total + sign * 2 * racks[1].points();
                    }
                    board.play(self.shared.lexicon, &play);
                    passed = false;
                }
                None if passed => {
                    return total + sign * (racks[1].points() - racks[0].points());
                }
                None => passed = true,
            }
            racks.swap(0, 1);
            known.swap(0, 1);
            player = 1 - player;
            sign = -sign;
        }
    }

    /// The best looking move.
    fn best(&self, player: usize, board: &Board, racks: &[Rack; 2], known: Known) -> Option<Move> {
        let rack = &racks[0];
        let changed = changed_lines(board, known.board);
        let counts = self.shared.counts(player, rack) | HIGH;
        let (letters, points) = (rack.len(), rack.points());
        let opponent = racks[1].points();
        let equity = |option: &Playable| {
            let is_last = option.play.placed as usize == letters;
            let left = points - i32::from(option.points);
            i32::from(option.play.score) + burden(is_last, left, opponent)
        };
        let mut best = known
            .list
            .iter()
            .filter(|option| {
                !changed[usize::from(option.play.vertical)][option.play.line as usize]
                    && (counts - option.uses) & HIGH == HIGH
            })
            .map(|option| (equity(option), option))
            .max_by_key(|(equity, _)| *equity)
            .map(|(equity, option)| Move {
                equity: equity as f32,
                ..option.play
            });

        let mut leaves = RackLeaves::zero(rack);
        let mut tiles = [0; RACK_SIZE];
        for index in 0..=leaves.full() {
            let kept = leaves.letters(rack, index, &mut tiles);
            let left = tiles[..kept].iter().map(|&tile| tile_value(tile)).sum();
            leaves.set(index, burden(kept == 0, left, opponent) as f32);
        }
        each_changed(&changed, |place| {
            moves::find_in_line(self.shared.lexicon, board, place, rack, &leaves, &mut best);
        });
        best
    }
}

/// Letters that stay are bad, using them all ends the game.
fn burden(is_last: bool, left: i32, opponent: i32) -> i32 {
    if is_last { 2 * opponent } else { -8 - 2 * left }
}

/// Which move is it? Never zero.
fn identity(play: &Move) -> u32 {
    let place = u64::from(play.line) << 1 | u64::from(play.vertical);
    let hash = play.placed().fold(place + 1, |hash, (position, tile)| {
        (hash ^ (position as u64) << 8 ^ u64::from(tile)).wrapping_mul(0x9e37_79b9_7f4a_7c15)
    });
    (hash >> 32) as u32 | 1
}

/// Positions that were already searched.
struct Table {
    /// The key combined with the entry, so that a mix of two writes is recognised, and the entry.
    slots: Vec<(AtomicU64, AtomicU64)>,
}

#[derive(Clone, Copy)]
struct Entry {
    value: i16,
    depth: u8,
    bound: Bound,
    /// Nothing below was only estimated.
    complete: bool,
    /// `identity` of the best move.
    best: u32,
}

#[derive(Clone, Copy, PartialEq)]
enum Bound {
    Exact = 1,
    Lower = 2,
    Upper = 3,
}

impl Table {
    const SIZE: usize = 1 << 19;

    fn new() -> Self {
        let slots = (0..Self::SIZE).map(|_| Default::default()).collect();
        Table { slots }
    }

    fn get(&self, key: u64) -> Option<Entry> {
        let (check, data) = &self.slots[key as usize % Self::SIZE];
        let data = data.load(Ordering::Relaxed);
        if check.load(Ordering::Relaxed) ^ data != key {
            return None;
        }
        let bound = match data >> 24 & 3 {
            1 => Bound::Exact,
            2 => Bound::Lower,
            3 => Bound::Upper,
            _ => return None,
        };
        Some(Entry {
            value: data as i16,
            depth: (data >> 16) as u8,
            bound,
            complete: data >> 26 & 1 != 0,
            best: (data >> 32) as u32,
        })
    }

    fn set(&self, key: u64, entry: Entry) {
        let data = u64::from(entry.value as u16)
            | u64::from(entry.depth) << 16
            | (entry.bound as u64) << 24
            | u64::from(entry.complete) << 26
            | u64::from(entry.best) << 32;
        let (check, slot) = &self.slots[key as usize % Self::SIZE];
        slot.store(data, Ordering::Relaxed);
        check.store(key ^ data, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::board::EMPTY;
    use crate::leaves::LeaveModel;
    use crate::state::State;

    /// Tries simply everything.
    fn brute_force(lexicon: &Lexicon, state: &State) -> i32 {
        let player = state.turn;
        let before = state.lead(player);
        let rack = &state.racks[player];
        let mut plays: Vec<Move> = vec![];
        moves::find(
            lexicon,
            &state.board,
            rack,
            &RackLeaves::zero(rack),
            &mut plays,
        );
        let actions = plays.into_iter().map(Action::Play).chain([Action::Pass]);
        let values = actions.map(|action| {
            let mut next = state.clone();
            next.apply(lexicon, &action, &mut Rng::new(0));
            // two passes are enough to know that nobody wants to play
            if next.scoreless == 2 {
                next.apply(lexicon, &Action::Pass, &mut Rng::new(0));
                next.apply(lexicon, &Action::Pass, &mut Rng::new(0));
            }
            let gained = next.lead(player) - before;
            let rest = if next.ended {
                0
            } else {
                brute_force(lexicon, &next)
            };
            gained - rest
        });
        values.max().expect("passing is always possible")
    }

    #[test]
    fn finds_the_same_as_brute_force() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../dictionary/combined.dic");
        let words = std::fs::read_to_string(path).expect("the dictionary is in the repository");
        let short = words.lines().filter(|word| word.chars().count() <= 5);
        let lexicon = Lexicon::new(short.step_by(5));
        let model = LeaveModel::zero();
        let mut compared = 0;
        for seed in 0..80 {
            let mut rng = Rng::new(seed);
            let mut state = State::new(&mut rng);
            for _ in 0..6 {
                let (action, _) = state.best(&lexicon, &model);
                state.apply(&lexicon, &action, &mut rng);
            }
            if state.ended || state.board.sides[0].tiles.iter().all(|&tile| tile == EMPTY) {
                continue;
            }
            // only a few letters stay, without jokers
            state.bag.clear();
            state.scoreless = 0;
            state.racks = state
                .racks
                .map(|rack| rack.tiles().filter(|&t| t != JOKER).take(3).collect());
            let player = state.turn;
            let rack = state.racks[player];
            let mut plays: Vec<Move> = vec![];
            moves::find(
                &lexicon,
                &state.board,
                &rack,
                &RackLeaves::zero(&rack),
                &mut plays,
            );
            let actions: Vec<Action> = plays
                .into_iter()
                .map(Action::Play)
                .chain([Action::Pass])
                .collect();
            let endgame = Endgame {
                lexicon: &lexicon,
                board: &state.board,
                racks: [rack, state.racks[1 - player]],
                passed: false,
                deadline: Instant::now() + Duration::from_secs(60),
                threads: 2,
            };
            let (solved, complete) = endgame.solve(&actions, actions.len(), 0);
            assert!(complete);
            let best = solved.iter().map(|solved| solved.value).max();
            assert_eq!(best, Some(brute_force(&lexicon, &state)), "game {seed}");
            compared += usize::from(actions.len() > 3);
        }
        assert!(compared > 20, "{compared}");
    }
}
