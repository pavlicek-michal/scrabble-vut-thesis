/*
 * Mentat - A Scrabble AI
 * Created as a part of Bachelor's thesis at VUT Brno
 * Author: Michal Pavlíček xpavlim00
 * Description: Specifies the main library for the Mentat Scrabble AI.
 *              Contains vital data structure ScrabblePlay and function load_dictionary.
 */

pub mod board;
pub mod char_utils;
pub mod dawg;
pub mod dictionary;
pub mod engine;
pub mod gaddag;
pub mod notation;
pub mod simulation;
pub mod trie;

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

use serde::Serialize;

use board::{BoardPosition, Direction};
use dictionary::Dictionary;
use gaddag::JokerPositions;

/**
 * Struct representing a play in Scrabble.
 * Contains information about the word played, its position on the board,
 * score, value, direction, joker positions, rack leave,
 * whether it's a bingo, and the player number.
 */
#[derive(Serialize, Clone, Debug)]
pub struct ScrabblePlay {
    pub word: String,
    pub position: BoardPosition,
    pub score: usize,
    pub value: f64,
    pub monte_carlo_value: f64,
    pub direction: Direction,
    pub joker_positions: JokerPositions,
    pub rack_leave: Rack,
    pub bingo: bool,
    pub player: usize,
}

//                letter, how many of them
type Rack = HashMap<char, usize>;

/**
 * Function to load a dictionary from a file.
 * The dictionary is expected to have one word per line.
 * The function reads the file, creates a GADDAG data structure, and inserts each word into it.
 * Returns the populated Dictionary.
 */
pub fn load_dictionary(path: &Path) -> io::Result<Dictionary> {
    let dict_file = fs::read_to_string(path)?;
    let mut dict = Dictionary::gaddag();

    for word in dict_file.lines() {
        let word = word.to_uppercase();
        dict.insert(word.as_str());
    }

    Ok(dict)
}
