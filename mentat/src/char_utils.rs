use std::collections::HashMap;

/* There is 39 distinct letters in Czech version of Scrabble */
pub const NUM_LETTERS: usize = 42;

/* these are the letters */
pub const LETTERS: [char; NUM_LETTERS] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'R', 'S', 'T',
    'U', 'V', 'X', 'Y', 'Z', 'Á', 'Č', 'Ď', 'É', 'Ě', 'Í', 'Ň', 'Ó', 'Ř', 'Š', 'Ť', 'Ů', 'Ú', 'Ý',
    'Ž', 'W', 'Q', '*',
];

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

// how many tiles are there for each letter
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

pub fn index_to_char(index: usize) -> char {
    if index < 16 {
        return (index as u8 + 'A' as u8) as char;
    } else if index >= 16 && index < 21 {
        return (index as u8 + 'A' as u8 + 1) as char;
    } else if index >= 21 && index < 24 {
        return (index as u8 + 'A' as u8 + 2) as char;
    } else if index == 24 {
        return 'Á';
    } else if index == 25 {
        return 'Č';
    } else if index == 26 {
        return 'Ď';
    } else if index == 27 {
        return 'É';
    } else if index == 28 {
        return 'Ě';
    } else if index == 29 {
        return 'Í';
    } else if index == 30 {
        return 'Ň';
    } else if index == 31 {
        return 'Ó';
    } else if index == 32 {
        return 'Ř';
    } else if index == 33 {
        return 'Š';
    } else if index == 34 {
        return 'Ť';
    } else if index == 35 {
        return 'Ů';
    } else if index == 36 {
        return 'Ú';
    } else if index == 37 {
        return 'Ý';
    } else if index == 38 {
        return 'Ž';
    } else if index == 39 {
        return 'W';
    } else if index == 40 {
        return 'Q';
    } else if index == 41 {
        return '*';
    } else {
        panic!("Invalid index: {}", index);
    }
}

pub fn char_to_index(chr: char) -> usize {
    if chr >= 'A' && chr <= 'P' {
        return chr as usize - 'A' as usize;
    } else if chr >= 'Q' && chr <= 'V' {
        return chr as usize - 'A' as usize - 1;
    } else if chr >= 'W' && chr <= 'Z' {
        return chr as usize - 'A' as usize - 2;
    } else if chr == 'Á' {
        return 24;
    } else if chr == 'Č' {
        return 25;
    } else if chr == 'Ď' {
        return 26;
    } else if chr == 'É' {
        return 27;
    } else if chr == 'Ě' {
        return 28;
    } else if chr == 'Í' {
        return 29;
    } else if chr == 'Ň' {
        return 30;
    } else if chr == 'Ó' {
        return 31;
    } else if chr == 'Ř' {
        return 32;
    } else if chr == 'Š' {
        return 33;
    } else if chr == 'Ť' {
        return 34;
    } else if chr == 'Ů' {
        return 35;
    } else if chr == 'Ú' {
        return 36;
    } else if chr == 'Ý' {
        return 37;
    } else if chr == 'Ž' {
        return 38;
    } else if chr == 'W' {
        return 39;
    } else if chr == 'Q' {
        return 40;
    } else if chr == '*' {
        return 41;
    } else {
        char_to_index(chr.to_uppercase().next().unwrap())
    }
}
