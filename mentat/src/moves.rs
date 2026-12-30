//! Finds every word that can be laid. Follows S. Gordon: A Faster Scrabble Move Generation
//! Algorithm (1994), but counts the points on the way and copies nothing.

use crate::board::{Board, EMPTY, LETTER_MULTIPLIER, NOTHING, SIZE, Side, WORD_MULTIPLIER};
use crate::leaves::RackLeaves;
use crate::letters::{JOKER, JOKER_FLAG, VALUES, tile_value};
use crate::lexicon::{Arc, Lexicon, Node, SEPARATOR};
use crate::rack::{RACK_SIZE, Rack};

const BINGO_BONUS: i32 = 50;

/// A word laid on the board.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move {
    /// New tiles by their position in the line, `EMPTY` elsewhere.
    pub tiles: [u8; SIZE],
    pub vertical: bool,
    /// Row, or column when vertical.
    pub line: u8,
    /// The first and the last square of the whole word.
    pub start: u8,
    pub end: u8,
    pub placed: u8,
    pub score: i16,
    /// Points and the value of the letters that stay on the rack.
    pub equity: f32,
}

impl Move {
    /// Positions in the line and new tiles.
    pub fn placed(&self) -> impl Iterator<Item = (usize, u8)> + '_ {
        let word = self.start as usize..=self.end as usize;
        word.map(|position| (position, self.tiles[position]))
            .filter(|&(_, tile)| tile != EMPTY)
    }
}

/// Receives the moves.
pub trait Sink {
    /// Moves worth less aren't needed.
    fn threshold(&self) -> f32;
    fn add(&mut self, found: Move);
}

impl Sink for Vec<Move> {
    fn threshold(&self) -> f32 {
        f32::NEG_INFINITY
    }
    fn add(&mut self, found: Move) {
        self.push(found);
    }
}

/// Keeps the best move only.
impl Sink for Option<Move> {
    fn threshold(&self) -> f32 {
        self.as_ref().map_or(f32::NEG_INFINITY, |best| best.equity)
    }
    fn add(&mut self, found: Move) {
        *self = Some(found);
    }
}

/// Finds all moves of a rack. `leaves` are values of what can stay on it.
pub fn find(
    lexicon: &Lexicon,
    board: &Board,
    rack: &Rack,
    leaves: &RackLeaves,
    sink: &mut impl Sink,
) {
    for direction in 0..2 {
        for line in 0..SIZE {
            find_in_line(lexicon, board, (direction, line), rack, leaves, sink);
        }
    }
}

/// Finds moves in one row or column.
pub fn find_in_line(
    lexicon: &Lexicon,
    board: &Board,
    (direction, line): (usize, usize),
    rack: &Rack,
    leaves: &RackLeaves,
    sink: &mut impl Sink,
) {
    let mut previous = None;
    for anchor in 0..SIZE {
        if !board.is_anchor(direction, line, anchor) {
            continue;
        }
        let mut search = Search {
            lexicon,
            side: &board.sides[direction],
            leaves,
            sink,
            vertical: direction == 1,
            line,
            anchor,
            // words through the previous anchor were found there
            limit: previous.map_or(0, |previous| previous + 1),
            rack: *rack,
            tiles: [EMPTY; SIZE],
            placed: 0,
            kept: leaves.full(),
        };
        search.left(anchor, lexicon.root(), Points::default());
        previous = Some(anchor);
    }
}

#[derive(Clone, Copy)]
struct Points {
    word: i32,
    multiplier: i32,
    across: i32,
}

impl Default for Points {
    fn default() -> Self {
        Points {
            word: 0,
            multiplier: 1,
            across: 0,
        }
    }
}

struct Search<'a, S> {
    lexicon: &'a Lexicon,
    side: &'a Side,
    leaves: &'a RackLeaves,
    sink: &'a mut S,
    vertical: bool,
    line: usize,
    anchor: usize,
    limit: usize,
    rack: Rack,
    tiles: [u8; SIZE],
    placed: usize,
    /// Index of the letters that stay in `leaves`.
    kept: usize,
}

impl<S: Sink> Search<'_, S> {
    #[inline]
    fn tile(&self, position: usize) -> u8 {
        self.side.tiles[self.line * SIZE + position]
    }

    fn is_free(&self, position: usize) -> bool {
        position >= SIZE || self.tile(position) == EMPTY
    }

    /// Tries every letter on a square and calls `next` with it.
    #[inline]
    fn each_letter(
        &mut self,
        position: usize,
        node: Node,
        points: Points,
        next: impl Fn(&mut Self, Arc, Points),
    ) {
        let tile = self.tile(position);
        if tile != EMPTY {
            if let Some(arc) = self.lexicon.step(node, tile & !JOKER_FLAG) {
                let word = points.word + tile_value(tile);
                next(self, arc, Points { word, ..points });
            }
            return;
        }

        let square = self.line * SIZE + position;
        let children = self.lexicon.children(node);
        let has_joker = self.rack.count(JOKER) > 0;
        let mut letters = children & self.side.allowed[square];
        if !has_joker {
            letters &= self.rack.letters();
        }
        while letters != 0 {
            let letter = letters.trailing_zeros() as u8;
            letters &= letters - 1;
            let arc = self.lexicon.arc(node, children, letter);
            if self.rack.count(letter) > 0 {
                let value = i32::from(VALUES[letter as usize]);
                self.lay(position, letter, letter, value, arc, points, &next);
            }
            if has_joker {
                self.lay(position, JOKER, letter | JOKER_FLAG, 0, arc, points, &next);
            }
        }
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn lay(
        &mut self,
        position: usize,
        used: u8,
        tile: u8,
        value: i32,
        arc: Arc,
        points: Points,
        next: &impl Fn(&mut Self, Arc, Points),
    ) {
        let square = self.line * SIZE + position;
        let value = value * i32::from(LETTER_MULTIPLIER[square]);
        let multiplier = i32::from(WORD_MULTIPLIER[square]);
        let across = match self.side.across[square] {
            NOTHING => 0,
            across => (i32::from(across) + value) * multiplier,
        };
        let points = Points {
            word: points.word + value,
            multiplier: points.multiplier * multiplier,
            across: points.across + across,
        };
        let step = self.leaves.step(used);
        self.rack.remove(used);
        self.tiles[position] = tile;
        self.placed += 1;
        self.kept -= step;
        next(self, arc, points);
        self.kept += step;
        self.placed -= 1;
        self.tiles[position] = EMPTY;
        self.rack.add(used);
    }

    /// From the anchor to the left.
    fn left(&mut self, position: usize, node: Node, points: Points) {
        self.each_letter(position, node, points, |search, arc, points| {
            let starts_here = position == 0 || search.is_free(position - 1);
            if arc.is_word() && starts_here && search.is_free(search.anchor + 1) {
                search.record(position, search.anchor, points);
            }
            let node = arc.node();
            if position > 0 && (!starts_here || position > search.limit) {
                search.left(position - 1, node, points);
            }
            if starts_here
                && search.anchor + 1 < SIZE
                && let Some(arc) = search.lexicon.step(node, SEPARATOR)
            {
                search.right(search.anchor + 1, arc.node(), position, points);
            }
        });
    }

    /// From the anchor to the right.
    fn right(&mut self, position: usize, node: Node, start: usize, points: Points) {
        self.each_letter(position, node, points, |search, arc, points| {
            if arc.is_word() && search.is_free(position + 1) {
                search.record(start, position, points);
            }
            if position + 1 < SIZE {
                search.right(position + 1, arc.node(), start, points);
            }
        });
    }

    #[inline]
    fn record(&mut self, start: usize, end: usize, points: Points) {
        let mut score = points.word * points.multiplier + points.across;
        if self.placed == RACK_SIZE {
            score += BINGO_BONUS;
        }
        let equity = score as f32 + self.leaves.value(self.kept);
        if equity <= self.sink.threshold() {
            return;
        }
        // one tile that makes words in both directions was already found in the first one
        if self.placed == 1 && self.vertical {
            let position = (start..=end).find(|&p| self.tiles[p] != EMPTY);
            let square = self.line * SIZE + position.unwrap_or(start);
            if self.side.across[square] != NOTHING {
                return;
            }
        }
        self.sink.add(Move {
            tiles: self.tiles,
            vertical: self.vertical,
            line: self.line as u8,
            start: start as u8,
            end: end as u8,
            placed: self.placed as u8,
            score: score as i16,
            equity,
        });
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::board::Board;
    use crate::leaves::LeaveModel;
    use crate::letters::index_of;
    use crate::rng::Rng;
    use crate::state::State;

    type Grid = [[u8; SIZE]; SIZE];
    /// New tiles: row, column, letter.
    type Placed = Vec<(usize, usize, u8)>;

    fn grid(board: &Board) -> Grid {
        let tiles = &board.sides[0].tiles;
        std::array::from_fn(|row| std::array::from_fn(|col| tiles[row * SIZE + col]))
    }

    /// Are all words on the board in the dictionary?
    fn is_valid(lexicon: &Lexicon, grid: &Grid) -> bool {
        let text = |tile: u8| crate::letters::LETTERS[(tile & !JOKER_FLAG) as usize];
        let rows = grid.iter().map(|row| row.to_vec());
        let columns = (0..SIZE).map(|col| grid.iter().map(|row| row[col]).collect());
        rows.chain(columns).all(|line: Vec<u8>| {
            line.split(|&tile| tile == EMPTY)
                .filter(|word| word.len() > 1)
                .all(|word| lexicon.contains(&word.iter().map(|&t| text(t)).collect::<String>()))
        })
    }

    /// Lays every word on every place.
    fn brute_force(lexicon: &Lexicon, words: &[Vec<u8>], state: &State) -> BTreeSet<Placed> {
        let before = grid(&state.board);
        let mut found = BTreeSet::new();
        for vertical in [false, true] {
            for (line, word) in (0..SIZE).flat_map(|line| words.iter().map(move |w| (line, w))) {
                for start in 0..=SIZE - word.len() {
                    let place = |i: usize| {
                        if vertical {
                            (start + i, line)
                        } else {
                            (line, start + i)
                        }
                    };
                    let mut rack = state.racks[state.turn];
                    let mut after = before;
                    let mut placed = vec![];
                    let mut fits = true;
                    for (i, &letter) in word.iter().enumerate() {
                        let (row, col) = place(i);
                        if before[row][col] != EMPTY {
                            fits &= before[row][col] & !JOKER_FLAG == letter;
                        } else if rack.count(letter) > 0 {
                            rack.remove(letter);
                            after[row][col] = letter;
                            placed.push((row, col, letter));
                        } else {
                            fits = false;
                        }
                    }
                    let filled = |row: usize, col: usize| {
                        before
                            .get(row)
                            .and_then(|line| line.get(col))
                            .is_some_and(|&t| t != EMPTY)
                    };
                    let connected = placed.iter().any(|&(row, col, _)| {
                        filled(row + 1, col)
                            || filled(row, col + 1)
                            || filled(row.wrapping_sub(1), col)
                            || filled(row, col.wrapping_sub(1))
                            || state.board.is_empty && (row, col) == (SIZE / 2, SIZE / 2)
                    });
                    if fits && connected && is_valid(lexicon, &after) {
                        placed.sort_unstable();
                        found.insert(placed);
                    }
                }
            }
        }
        found
    }

    #[test]
    fn finds_every_word() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../dictionary/combined.dic");
        let text = std::fs::read_to_string(path).expect("the dictionary is in the repository");
        let short = text
            .lines()
            .filter(|word| (2..=5).contains(&word.chars().count()));
        let list: Vec<&str> = short.step_by(12).collect();
        let lexicon = Lexicon::new(list.iter().copied());
        let letters = |word: &&str| {
            let upper = word.chars().flat_map(char::to_uppercase);
            upper.map(index_of).collect::<Option<Vec<u8>>>()
        };
        let words: Vec<Vec<u8>> = list.iter().filter_map(letters).collect();

        let mut compared = 0;
        for seed in 0..9 {
            let mut rng = Rng::new(seed);
            let mut state = State::new(&mut rng);
            while !state.ended {
                let rack = &mut state.racks[state.turn];
                while rack.has_joker() {
                    rack.remove(JOKER);
                    rack.add(0);
                }
                let mut moves: Vec<Move> = vec![];
                find(
                    &lexicon,
                    &state.board,
                    rack,
                    &RackLeaves::zero(rack),
                    &mut moves,
                );
                let found: BTreeSet<Placed> = moves
                    .iter()
                    .map(|play| {
                        let line = play.line as usize;
                        play.placed()
                            .map(|(at, tile)| {
                                if play.vertical {
                                    (at, line, tile)
                                } else {
                                    (line, at, tile)
                                }
                            })
                            .collect()
                    })
                    .collect();
                assert_eq!(found.len(), moves.len(), "a move was found twice");
                assert_eq!(found, brute_force(&lexicon, &words, &state));
                compared += found.len();
                let (action, _) = state.best(&lexicon, &LeaveModel::zero());
                state.apply(&lexicon, &action, &mut rng);
            }
        }
        assert!(compared > 500, "{compared}");
    }
}
