//! Czech letters, their values and counts. Inside the engine a letter is its index in `LETTERS`.

/// 41 letters and the joker. Q and W have no tile, only a joker can stand for them.
pub const NUM_LETTERS: usize = 42;
pub const JOKER: u8 = 41;
/// Added to a letter on the board that is played by a joker.
pub const JOKER_FLAG: u8 = 0x80;

pub const LETTERS: [char; NUM_LETTERS] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'R', 'S', 'T',
    'U', 'V', 'X', 'Y', 'Z', 'Á', 'Č', 'Ď', 'É', 'Ě', 'Í', 'Ň', 'Ó', 'Ř', 'Š', 'Ť', 'Ů', 'Ú', 'Ý',
    'Ž', 'W', 'Q', '*',
];

/// Points for each letter.
pub const VALUES: [u8; NUM_LETTERS] = [
    1, 3, 2, 1, 1, 5, 5, 2, 1, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 2, 1, 10, 2, 2, 2, 4, 8, 3, 3, 2, 6,
    7, 4, 4, 7, 4, 5, 4, 4, 0, 0, 0,
];

/// How many tiles of each letter there are.
pub const COUNTS: [u8; NUM_LETTERS] = [
    5, 2, 3, 3, 5, 1, 1, 3, 4, 2, 3, 3, 3, 5, 6, 3, 3, 4, 4, 3, 4, 1, 2, 2, 2, 1, 1, 2, 2, 3, 1, 1,
    2, 2, 1, 1, 1, 2, 1, 0, 0, 2,
];

/// Index of an uppercase letter or '*'.
pub fn index_of(letter: char) -> Option<u8> {
    LETTERS.iter().position(|&l| l == letter).map(|i| i as u8)
}

/// Value of a tile on the board, zero for a joker.
pub fn tile_value(tile: u8) -> i32 {
    if tile & JOKER_FLAG != 0 {
        0
    } else {
        i32::from(VALUES[tile as usize])
    }
}
