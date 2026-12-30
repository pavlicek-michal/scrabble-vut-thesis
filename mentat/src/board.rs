//! The board and what can be laid on its squares.

use crate::letters::{JOKER_FLAG, tile_value};
use crate::lexicon::{Lexicon, SEPARATOR};
use crate::moves::Move;

pub const SIZE: usize = 15;
const SQUARES: usize = SIZE * SIZE;
/// No tile.
pub const EMPTY: u8 = 0xff;
/// Any letter can be laid.
pub const ANY: u64 = (1 << SEPARATOR) - 1;
const CENTER: usize = SIZE / 2;

/// How many times a premium square multiplies the letter and the word.
#[rustfmt::skip]
const PREMIUMS: [&[u8; SIZE]; SIZE] = [
    b"#..'...#...'..#",
    b".+...\"...\"...+.",
    b"..+...'.'...+..",
    b"'..+...'...+..'",
    b"....+.....+....",
    b".\"...\"...\"...\".",
    b"..'...'.'...'..",
    b"#..'...+...'..#",
    b"..'...'.'...'..",
    b".\"...\"...\"...\".",
    b"....+.....+....",
    b"'..+...'...+..'",
    b"..+...'.'...+..",
    b".+...\"...\"...+.",
    b"#..'...#...'..#",
];

const fn multipliers(two: u8, three: u8) -> [u8; SQUARES] {
    let mut result = [1; SQUARES];
    let mut square = 0;
    while square < SQUARES {
        let premium = PREMIUMS[square / SIZE][square % SIZE];
        if premium == two {
            result[square] = 2;
        } else if premium == three {
            result[square] = 3;
        }
        square += 1;
    }
    result
}
/// The board is symmetrical, so they are the same in both directions.
pub static LETTER_MULTIPLIER: [u8; SQUARES] = multipliers(b'\'', b'"');
pub static WORD_MULTIPLIER: [u8; SQUARES] = multipliers(b'+', b'#');

/// One direction of play. Squares go along the words, so in the vertical one the board is turned.
#[derive(Clone)]
pub struct Side {
    /// Letters, with `JOKER_FLAG` for jokers, or `EMPTY`.
    pub tiles: [u8; SQUARES],
    /// Letters that make a word with the tiles across, a bit for each.
    pub allowed: [u64; SQUARES],
    /// Points of the tiles across, `NOTHING` when there are none.
    pub across: [i16; SQUARES],
}
pub const NOTHING: i16 = -1;

#[derive(Clone)]
pub struct Board {
    /// Horizontal and vertical.
    pub sides: [Side; 2],
    pub is_empty: bool,
}

impl Default for Board {
    fn default() -> Self {
        let side = Side {
            tiles: [EMPTY; SQUARES],
            allowed: [ANY; SQUARES],
            across: [NOTHING; SQUARES],
        };
        Board {
            sides: [side.clone(), side],
            is_empty: true,
        }
    }
}

/// Square seen from the other direction.
fn turned(square: usize) -> usize {
    square % SIZE * SIZE + square / SIZE
}

impl Board {
    /// `tiles` are rows of letters, with `JOKER_FLAG` for jokers, or `EMPTY`.
    pub fn new(lexicon: &Lexicon, tiles: &[u8; SQUARES]) -> Self {
        let mut board = Board::default();
        for (square, &tile) in tiles.iter().enumerate() {
            board.sides[0].tiles[square] = tile;
            board.sides[1].tiles[turned(square)] = tile;
        }
        board.is_empty = tiles.iter().all(|&tile| tile == EMPTY);
        for direction in 0..2 {
            for square in 0..SQUARES {
                board.update(lexicon, direction, square);
            }
        }
        board
    }

    pub fn play(&mut self, lexicon: &Lexicon, play: &Move) {
        let direction = usize::from(play.vertical);
        let line = usize::from(play.line) * SIZE;
        for (position, tile) in play.placed() {
            self.sides[direction].tiles[line + position] = tile;
            self.sides[1 - direction].tiles[position * SIZE + play.line as usize] = tile;
        }
        self.is_empty = false;
        // only squares next to the new words change
        self.update_around(lexicon, direction, line + usize::from(play.start));
        for (position, _) in play.placed() {
            self.update_around(lexicon, 1 - direction, position * SIZE + play.line as usize);
        }
    }

    /// Updates the empty squares at both ends of the word that goes through a square.
    fn update_around(&mut self, lexicon: &Lexicon, direction: usize, square: usize) {
        let tiles = &self.sides[direction].tiles;
        let (from, to) = (square / SIZE * SIZE, square / SIZE * SIZE + SIZE);
        let before = (from..square).rev().find(|&s| tiles[s] == EMPTY);
        let after = (square..to).find(|&s| tiles[s] == EMPTY);
        for end in [before, after].into_iter().flatten() {
            self.update(lexicon, direction, end);
        }
    }

    /// Finds what the tiles along `direction` allow on a square for words in the other one.
    fn update(&mut self, lexicon: &Lexicon, direction: usize, square: usize) {
        let tiles = &self.sides[direction].tiles;
        if tiles[square] != EMPTY {
            return;
        }
        let (from, to) = (square / SIZE * SIZE, square / SIZE * SIZE + SIZE);
        let start = (from..square)
            .rev()
            .take_while(|&s| tiles[s] != EMPTY)
            .last()
            .unwrap_or(square);
        let end = (square + 1..to).find(|&s| tiles[s] == EMPTY).unwrap_or(to);
        let (before, after) = (&tiles[start..square], &tiles[square + 1..end]);

        let (allowed, across) = if before.is_empty() && after.is_empty() {
            (ANY, NOTHING)
        } else {
            let points: i32 = before
                .iter()
                .chain(after)
                .map(|&tile| tile_value(tile))
                .sum();
            (fitting(lexicon, before, after), points as i16)
        };
        let other = &mut self.sides[1 - direction];
        other.allowed[turned(square)] = allowed;
        other.across[turned(square)] = across;
    }

    /// Can other words be laid in a row or column than on the `other` board?
    pub fn differs(&self, other: &Board, direction: usize, line: usize) -> bool {
        let (mine, theirs) = (&self.sides[direction], &other.sides[direction]);
        let range = line * SIZE..(line + 1) * SIZE;
        mine.tiles[range.clone()] != theirs.tiles[range.clone()]
            || mine.across[range.clone()] != theirs.across[range.clone()]
            || mine.allowed[range.clone()] != theirs.allowed[range]
    }

    /// Must a word go through this empty square? Every new word covers at least one such.
    #[inline]
    pub fn is_anchor(&self, direction: usize, line: usize, position: usize) -> bool {
        let side = &self.sides[direction];
        let square = line * SIZE + position;
        if side.tiles[square] != EMPTY {
            return false;
        }
        if self.is_empty {
            return line == CENTER && position == CENTER;
        }
        side.across[square] != NOTHING
            || position > 0 && side.tiles[square - 1] != EMPTY
            || position + 1 < SIZE && side.tiles[square + 1] != EMPTY
    }
}

/// Letters that make a word between `before` and `after`.
fn fitting(lexicon: &Lexicon, before: &[u8], after: &[u8]) -> u64 {
    let walk = |node, tiles: &mut dyn Iterator<Item = &u8>| {
        let mut node = node;
        for tile in tiles {
            node = lexicon.step(node, tile & !JOKER_FLAG)?.node();
        }
        Some(node)
    };
    if before.is_empty() {
        let node = walk(lexicon.root(), &mut after.iter().rev());
        return node.map_or(0, |node| lexicon.endings(node));
    }
    let node = walk(lexicon.root(), &mut before.iter().rev())
        .and_then(|node| lexicon.step(node, SEPARATOR));
    let Some(node) = node.map(|arc| arc.node()) else {
        return 0;
    };
    let Some((last, middle)) = after.split_last() else {
        return lexicon.endings(node);
    };
    let children = lexicon.children(node) & ANY;
    (0..SEPARATOR)
        .filter(|letter| children >> letter & 1 != 0)
        .filter(|&letter| {
            lexicon
                .step(node, letter)
                .and_then(|arc| walk(arc.node(), &mut middle.iter()))
                .and_then(|node| lexicon.step(node, last & !JOKER_FLAG))
                .is_some_and(|arc| arc.is_word())
        })
        .fold(0, |allowed, letter| allowed | 1 << letter)
}
