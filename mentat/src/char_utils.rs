/*
 * Mentat - A Scrabble AI
 * Created as a part of Bachelor's thesis at VUT Brno
 * Author: Michal Pavlíček xpavlim00
 * Description: Contains helper function for working with letters and their values.
 */

/* There are 42 distinct letters in Czech version of Scrabble */
pub const NUM_LETTERS: usize = 42;

/* List of all Czech letters in Scrabble */
pub const LETTERS: [char; NUM_LETTERS] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'R', 'S', 'T',
    'U', 'V', 'X', 'Y', 'Z', 'Á', 'Č', 'Ď', 'É', 'Ě', 'Í', 'Ň', 'Ó', 'Ř', 'Š', 'Ť', 'Ů', 'Ú', 'Ý',
    'Ž', 'W', 'Q', '*',
];

/* A value of each letter in Scrabble */
pub const LETTER_VALUES: [(char, u8); NUM_LETTERS] = [
    ('A', 1),
    ('B', 3),
    ('C', 2),
    ('D', 1),
    ('E', 1),
    ('F', 5),
    ('G', 5),
    ('H', 2),
    ('I', 1),
    ('J', 2),
    ('K', 1),
    ('L', 1),
    ('M', 2),
    ('N', 1),
    ('O', 1),
    ('P', 1),
    ('R', 1),
    ('S', 1),
    ('T', 1),
    ('U', 2),
    ('V', 1),
    ('X', 10),
    ('Y', 2),
    ('Z', 2),
    ('Á', 2),
    ('Č', 4),
    ('Ď', 8),
    ('É', 3),
    ('Ě', 3),
    ('Í', 2),
    ('Ň', 6),
    ('Ó', 7),
    ('Ř', 4),
    ('Š', 4),
    ('Ť', 7),
    ('Ů', 4),
    ('Ú', 5),
    ('Ý', 4),
    ('Ž', 4),
    ('W', 0),
    ('Q', 0),
    ('*', 0),
];

/* How many times each letter is in the letter bag */
pub const LETTER_COUNTS: [(char, u8); NUM_LETTERS] = [
    ('A', 5),
    ('B', 2),
    ('C', 3),
    ('D', 3),
    ('E', 5),
    ('F', 1),
    ('G', 1),
    ('H', 3),
    ('I', 4),
    ('J', 2),
    ('K', 3),
    ('L', 3),
    ('M', 3),
    ('N', 5),
    ('O', 6),
    ('P', 3),
    ('R', 3),
    ('S', 4),
    ('T', 4),
    ('U', 3),
    ('V', 4),
    ('X', 1),
    ('Y', 2),
    ('Z', 2),
    ('Á', 2),
    ('Č', 1),
    ('Ď', 1),
    ('É', 2),
    ('Ě', 2),
    ('Í', 3),
    ('Ň', 1),
    ('Ó', 1),
    ('Ř', 2),
    ('Š', 2),
    ('Ť', 1),
    ('Ů', 1),
    ('Ú', 1),
    ('Ý', 2),
    ('Ž', 1),
    ('W', 0),
    ('Q', 0),
    ('*', 2),
];

/**
 * Convert a character to an index in the range 0-41.
 * The index is used to access the letter values and counts.
 * It speeds up the generation of valid moves.
 */
pub fn char_to_index(chr: char) -> usize {
    if chr >= 'A' && chr <= 'Z' {
        return chr as usize - 'A' as usize;
    } else if chr == 'Á' {
        return 26;
    } else if chr == 'Č' {
        return 27;
    } else if chr == 'Ď' {
        return 28;
    } else if chr == 'É' {
        return 29;
    } else if chr == 'Ě' {
        return 30;
    } else if chr == 'Í' {
        return 31;
    } else if chr == 'Ň' {
        return 32;
    } else if chr == 'Ó' {
        return 33;
    } else if chr == 'Ř' {
        return 34;
    } else if chr == 'Š' {
        return 35;
    } else if chr == 'Ť' {
        return 36;
    } else if chr == 'Ů' {
        return 37;
    } else if chr == 'Ú' {
        return 38;
    } else if chr == 'Ý' {
        return 39;
    } else if chr == 'Ž' {
        return 40;
    } else if chr == '*' {
        return 41;
    } else {
        char_to_index(chr.to_uppercase().next().unwrap())
    }
}
