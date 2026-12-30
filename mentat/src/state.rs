//! A running game with both racks and the bag known: what simulations and the endgame play with.

use crate::board::Board;
use crate::leaves::{LeaveModel, RackLeaves};
use crate::letters::{COUNTS, JOKER, JOKER_FLAG};
use crate::lexicon::Lexicon;
use crate::moves::{self, Move};
use crate::rack::{RACK_SIZE, Rack};
use crate::rng::Rng;

/// The game ends after this many turns in a row without a word.
const MAX_SCORELESS: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Play(Move),
    /// Letters that go to the bag.
    Exchange(Rack),
    Pass,
}

#[derive(Clone)]
pub struct State {
    pub board: Board,
    /// The player on turn is `turn`.
    pub racks: [Rack; 2],
    pub scores: [i32; 2],
    pub turn: usize,
    /// Letters are drawn from the end.
    pub bag: Vec<u8>,
    pub scoreless: u8,
    pub ended: bool,
}

pub fn all_tiles() -> Vec<u8> {
    let letters = COUNTS.iter().enumerate();
    letters
        .flat_map(|(letter, &count)| std::iter::repeat_n(letter as u8, count as usize))
        .collect()
}

impl State {
    pub fn new(rng: &mut Rng) -> Self {
        let mut bag = all_tiles();
        rng.shuffle(&mut bag);
        let mut state = State {
            board: Board::default(),
            racks: [Rack::default(); 2],
            scores: [0; 2],
            turn: 0,
            bag,
            scoreless: 0,
            ended: false,
        };
        state.draw(0);
        state.draw(1);
        state
    }

    /// Points of the player minus the opponent's.
    pub fn lead(&self, player: usize) -> i32 {
        self.scores[player] - self.scores[1 - player]
    }

    fn draw(&mut self, player: usize) {
        for _ in self.racks[player].len()..RACK_SIZE {
            let Some(tile) = self.bag.pop() else { break };
            self.racks[player].add(tile);
        }
    }

    pub fn apply(&mut self, lexicon: &Lexicon, action: &Action, rng: &mut Rng) {
        let player = self.turn;
        self.scoreless += 1;
        match action {
            Action::Play(play) => {
                self.scoreless = 0;
                self.board.play(lexicon, play);
                self.scores[player] += i32::from(play.score);
                take(&mut self.racks[player], play);
                self.draw(player);
            }
            Action::Exchange(letters) => {
                for tile in letters.tiles() {
                    self.racks[player].remove(tile);
                }
                self.draw(player);
                for tile in letters.tiles() {
                    let at = rng.below(self.bag.len() + 1);
                    self.bag.insert(at, tile);
                }
            }
            Action::Pass => {}
        }
        self.turn = 1 - player;

        let went_out = self.racks[player].is_empty();
        if went_out || self.scoreless >= MAX_SCORELESS {
            self.ended = true;
            let left = self.racks.map(|rack| rack.points());
            self.scores[0] -= left[0];
            self.scores[1] -= left[1];
            if went_out {
                self.scores[player] += left[1 - player];
            }
        }
    }

    /// Values of the letters that the player on turn can keep.
    pub fn leaves(&self, model: &LeaveModel) -> RackLeaves {
        let opponent = self.racks[1 - self.turn].points();
        leaves(model, &self.racks[self.turn], self.bag.len(), opponent)
    }

    /// The best action without looking ahead and the value of the letters that stay.
    pub fn best(&self, lexicon: &Lexicon, model: &LeaveModel) -> (Action, f32) {
        let rack = &self.racks[self.turn];
        let leaves = self.leaves(model);
        let mut best = None;
        moves::find(lexicon, &self.board, rack, &leaves, &mut best);
        let exchange = best_exchange(rack, &leaves, self.bag.len());
        match (best, exchange) {
            (_, Some((letters, value))) if best.is_none_or(|play| play.equity < value) => {
                (Action::Exchange(letters), value)
            }
            (Some(play), _) => (Action::Play(play), play.equity - f32::from(play.score)),
            (None, _) => (Action::Pass, 0.0),
        }
    }
}

/// Removes the played letters.
pub fn take(rack: &mut Rack, play: &Move) {
    for (_, tile) in play.placed() {
        rack.remove(if tile & JOKER_FLAG != 0 { JOKER } else { tile });
    }
}

/// Values of what can stay, also near the end of the game, when letters become a burden.
pub fn leaves(model: &LeaveModel, rack: &Rack, bag: usize, opponent: i32) -> RackLeaves {
    let mut leaves = RackLeaves::new(model, rack);
    let size = rack.len();
    let mut tiles = [0; RACK_SIZE];
    for index in 0..=leaves.full() {
        let kept = leaves.letters(rack, index, &mut tiles);
        let drawn = size - kept;
        if drawn < bag {
            continue;
        }
        // the bag is empty after this move
        let points = tiles[..kept].iter().copied().collect::<Rack>().points();
        let value = if bag > 0 {
            leaves.value(index) / 2.0 - points as f32 / 2.0
        } else if kept == 0 {
            2.0 * opponent as f32
        } else {
            -8.0 - 2.0 * points as f32
        };
        leaves.set(index, value);
    }
    leaves
}

/// The most valuable exchange: the letters that go and the value of the ones that stay.
pub fn best_exchange(rack: &Rack, leaves: &RackLeaves, bag: usize) -> Option<(Rack, f32)> {
    exchanges(rack, leaves, bag).max_by(|a, b| a.1.total_cmp(&b.1))
}

/// All exchanges with the values of the letters that stay.
pub fn exchanges<'a>(
    rack: &'a Rack,
    leaves: &'a RackLeaves,
    bag: usize,
) -> impl Iterator<Item = (Rack, f32)> + 'a {
    let size = rack.len();
    (0..leaves.full()).filter_map(move |index| {
        let mut tiles = [0; RACK_SIZE];
        let kept = leaves.letters(rack, index, &mut tiles);
        if size - kept > bag {
            return None;
        }
        let mut gone = *rack;
        tiles[..kept].iter().for_each(|&tile| gone.remove(tile));
        Some((gone, leaves.value(index)))
    })
}
