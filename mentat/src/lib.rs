pub mod board;
pub mod char_utils;
pub mod dawg;
pub mod dictionary;
pub mod gaddag;
pub mod notation;
pub mod trie;

use std::collections::HashMap;
use std::error::Error;
use std::fs::{self};

use board::ScrabbleBoard;
use board::{BoardPosition, Direction, GRID_SIZE};
use dictionary::Dictionary;

// web
use actix_web::{post, web, App, HttpResponse, HttpServer, Responder};
use gaddag::JokerPositions;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct ScrabblePlay<'a> {
    pub word: String,
    pub position: BoardPosition,
    pub score: usize,
    pub direction: Direction,
    pub joker_positions: &'a JokerPositions,
}

pub fn load_dictionary(path: &str) -> Dictionary {
    println!("Path to dictionary: {}", path);
    let dict_file = fs::read_to_string(path).unwrap();
    let mut dict = Dictionary::gaddag();

    let mut i = 0;
    for word in dict_file.lines() {
        if i % 10000 == 0 {
            println!("Loaded {} words", i);
        }
        i += 1;
        let word = word.to_uppercase();
        dict.insert(word.as_str());
    }

    dict
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    /* let mut dict = Dictionary::gaddag();
    dict.insert("LEN"); */

    let mut dict = load_dictionary(&config.dict_path);

    let annotated_game = notation::load_game_from_file("./recorded_games/mcr_basta_vencl.gdg");
    let mut board = ScrabbleBoard::new(&dict);
    board.load_annotated_game(&annotated_game);
    board.display();

    // let mut board = ScrabbleBoard::new(&dict);
    // board.place_tile((6, 7), 'N').unwrap();

    let mut rack: HashMap<char, u8> = HashMap::new();
    rack.insert('*', 1);
    rack.insert('S', 1);
    rack.insert('L', 1);
    rack.insert('I', 1);
    rack.insert('V', 1);
    rack.insert('Y', 1);
    rack.insert('Č', 1);

    let mut plays: Vec<ScrabblePlay> = vec![];
    let mut generated_words: Vec<(String, BoardPosition, JokerPositions)> = vec![];

    board.get_anchors();
    board.display();

    for row in 0..GRID_SIZE {
        generated_words.extend(dict.row_plays(&board, &rack, row));
    }

    for (word, pos, jokers) in generated_words.iter() {
        let score = board.calculate_score(pos, &word, Direction::Horizontal, jokers, true);

        // notation word represents jokers as lowercase
        // and already placed tiles in ()
        let mut notation_word = String::new();
        let mut curr_pos = *pos;
        for letter in word.clone().chars() {
            if letter.is_uppercase() {
                // check if joker
                if jokers.contains(&curr_pos) {
                    notation_word.push(letter.to_ascii_lowercase());
                } else {
                    notation_word.push(letter);
                }
            } else if letter.is_lowercase() {
                notation_word.push('(');
                // check if joker
                if jokers.contains(&curr_pos) {
                    notation_word.push(letter.to_ascii_lowercase());
                } else {
                    notation_word.push(letter);
                }
                notation_word.push(')');
            }

            curr_pos.1 += 1;
        }

        let play = ScrabblePlay {
            word: notation_word,
            position: *pos,
            direction: Direction::Horizontal,
            joker_positions: jokers,
            score,
        };
        plays.push(play);
    }

    let mut generated_words: Vec<(String, BoardPosition, JokerPositions)> = vec![];
    board = board.transpose();
    board.get_anchors();
    board.display();

    for col in 0..GRID_SIZE {
        generated_words.extend(dict.row_plays(&board, &rack, col));
    }

    for (word, pos, jokers) in generated_words.iter() {
        let score = board.calculate_score(pos, &word, Direction::Horizontal, jokers, true);

        let play = ScrabblePlay {
            word: word.clone(),
            position: *pos,
            direction: Direction::Vertical,
            joker_positions: jokers,
            score,
        };
        plays.push(play);
    }

    // sort by play.
    plays.sort_by(|a, b| b.score.cmp(&a.score));

    for play in plays.iter() {
        println!(
            "Word: {}, Position: {:?}, Score: {}, Jokers: {:?}",
            play.word, play.position, play.score, play.joker_positions
        );
    }

    Ok(())
}

#[derive(Debug)]
pub struct Config {
    pub dict_path: String,
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();

        let dict_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a dict file path"),
        };

        Ok(Config { dict_path })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_complex() {
        let mut dict = Dictionary::gaddag();
        dict.insert("CAN");
        dict.insert("ANE");
        dict.insert("AH");
        dict.insert("BAN");
        dict.insert("BENCH");
        dict.insert("AD");
        dict.insert("END");
        dict.insert("ACE");
        dict.insert("ED");
        dict.insert("EDH");
        dict.insert("BED");
        dict.insert("AND");
        dict.insert("HAD");
        dict.insert("BAH");
        dict.insert("AN");
        dict.insert("BAD");
        dict.insert("BA");
        dict.insert("DE");
        dict.insert("BACKBENCH");
        dict.insert("AB");
        dict.insert("ANA");
        dict.insert("AE");
        dict.insert("BE");
        dict.insert("CAD");
        dict.insert("CAB");
        dict.insert("BEN");
        dict.insert("END");
        dict.insert("ANB");
        dict.insert("ABE");
        dict.insert("PROBE");

        dict.insert("BY");
        dict.insert("MY");
        dict.insert("AY");
        dict.insert("OY");
        dict.insert("MU");
        dict.insert("NU");
        dict.insert("XU");

        let mut rack: HashMap<char, u8> = HashMap::new();
        rack.insert('B', 1);
        rack.insert('A', 1);
        rack.insert('C', 1);
        rack.insert('K', 1);
        rack.insert('E', 1);
        rack.insert('N', 1);
        rack.insert('H', 1);
        rack.insert('D', 1);
        rack.insert('G', 1);
        rack.insert('P', 1);
        rack.insert('R', 1);
        rack.insert('O', 1);

        let mut board = ScrabbleBoard::new(&dict);
        board.place_tile((12, 0), 'A').unwrap();
        board.place_tile((12, 6), 'B').unwrap();
        board.place_tile((12, 7), 'E').unwrap();
        board.place_tile((12, 9), 'C').unwrap();
        board.place_tile((12, 13), 'D').unwrap();
        board.place_tile((13, 1), 'U').unwrap();
        board.place_tile((13, 2), 'Y').unwrap();

        board.get_anchors();

        board.display();

        let result = dict.row_plays(&board, &rack, 12);

        assert_eq!(result.len(), 37);
    }
}
/* #[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_right_generation_simple() {
        let mut dict = Dictionary::gaddag();
        dict.insert("HELLO");
        dict.insert("HELL");
        dict.insert("HALO");
        let mut rack: HashMap<char, u8> = HashMap::new();
        rack.insert('L', 2);
        rack.insert('O', 1);
        rack.insert('E', 1);
        let mut board = ScrabbleBoard::new(&dict);
        board.place_tile((5, 5), 'H').unwrap();
        let anchor: board::BoardPosition = (5, 6);

        let generated_words = dict.find_plays(&board, &anchor, &rack);
        println!("{:?}", generated_words);

        assert!(generated_words.contains(&"HELLO".to_string()));
        assert!(generated_words.contains(&"HELL".to_string()));
        assert_eq!(generated_words.len(), 2);
    }

    #[test]
    fn test_right_generation_letter_ahead() {
        let mut dict = Dictionary::gaddag();
        dict.insert("HELLO");
        dict.insert("HELL");
        dict.insert("HALO");
        let mut rack: HashMap<char, u8> = HashMap::new();
        rack.insert('L', 2);
        rack.insert('O', 1);
        rack.insert('E', 1);
        let mut board = ScrabbleBoard::new(&dict);
        board.place_tile((5, 5), 'H').unwrap();
        board.place_tile((5, 8), 'L').unwrap();
        let anchor: board::BoardPosition = (5, 6);

        let generated_words = dict.find_plays(&board, &anchor, &rack);
        println!("{:?}", generated_words);

        assert!(generated_words.contains(&"HELLO".to_string()));
        assert!(generated_words.contains(&"HELL".to_string()));
        assert_eq!(generated_words.len(), 2);
    }

    #[test]
    fn test_right_generation_prefix_ambiguity() {
        let mut dict = Dictionary::gaddag();
        dict.insert("TEST");
        dict.insert("TESTER");
        dict.insert("TESTING");
        let mut rack: HashMap<char, u8> = HashMap::new();
        rack.insert('E', 2);
        rack.insert('R', 1);
        rack.insert('I', 1);
        rack.insert('N', 1);
        rack.insert('G', 1);
        rack.insert('T', 1);
        rack.insert('S', 1);
        let mut board = ScrabbleBoard::new(&dict);
        board.place_tile((6, 6), 'T').unwrap();
        let anchor: board::BoardPosition = (6, 7);

        let generated_words = dict.find_plays(&board, &anchor, &rack);
        println!("{:?}", generated_words);

        assert!(generated_words.contains(&"TEST".to_string()));
        assert!(generated_words.contains(&"TESTER".to_string()));
        assert!(generated_words.contains(&"TESTING".to_string()));
        assert_eq!(generated_words.len(), 3);
    }

    #[test]
    fn test_right_generation_exact_letters_needed() {
        let mut dict = Dictionary::gaddag();
        dict.insert("CATS");
        dict.insert("CAST");
        dict.insert("CASH");
        let mut rack: HashMap<char, u8> = HashMap::new();
        rack.insert('S', 2);
        rack.insert('H', 1);
        rack.insert('T', 1);
        let mut board = ScrabbleBoard::new(&dict);
        board.place_tile((3, 3), 'C').unwrap();
        board.place_tile((3, 4), 'A').unwrap();
        let anchor: board::BoardPosition = (3, 5);

        let generated_words = dict.find_plays(&board, &anchor, &rack);
        println!("{:?}", generated_words);

        assert!(generated_words.contains(&"CATS".to_string()));
        assert!(generated_words.contains(&"CAST".to_string()));
        assert!(generated_words.contains(&"CASH".to_string()));
        assert_eq!(generated_words.len(), 3);
    }

    #[test]
    fn test_prefix_generation() {
        let mut dict = Dictionary::gaddag();
        dict.insert("HELLO");
        dict.insert("LOS");
        let mut rack: HashMap<char, u8> = HashMap::new();
        rack.insert('L', 1);
        rack.insert('E', 1);
        rack.insert('H', 1);
        rack.insert('S', 1);

        // Find LLEH*O in the dictionary, essentially
        let mut board = ScrabbleBoard::new(&dict);
        board.place_tile((5, 6), 'L').unwrap();
        board.place_tile((5, 7), 'O').unwrap();
        let anchor: board::BoardPosition = (5, 5);

        let generated_words = dict.find_plays(&board, &anchor, &rack);

        println!("Generated words: {:?}", generated_words);

        assert!(generated_words.contains(&"HELLO".to_string()));
        assert_eq!(generated_words.len(), 1);

        // The first check is not supposed to find "LOS", this one should
        let anchor = (5, 8);
        let generated_words = dict.find_plays(&board, &anchor, &rack);
        println!("Generated words: {:?}", generated_words);

        assert!(generated_words.contains(&"LOS".to_string()));
        assert_eq!(generated_words.len(), 1);
    }

    #[test]
    fn test_no_side_neighbors() {
        let mut dict = Dictionary::gaddag();
        dict.insert("HEY");
        let mut rack: HashMap<char, u8> = HashMap::new();
        rack.insert('E', 1);
        rack.insert('H', 1);
        rack.insert('Y', 1);

        // Find LLEH*O in the dictionary, essentially
        let mut board = ScrabbleBoard::new(&dict);
        board.cross_checks[5][5] = Some(vec!['H', 'E', 'Y']);
        board.place_tile((6, 5), 'L').unwrap();
        let anchor: board::BoardPosition = (5, 5);

        let generated_words = dict.find_plays(&board, &anchor, &rack);
        println!("Generated words: {:?}", generated_words);

        assert!(generated_words.contains(&"HEY".to_string()));
        assert_eq!(generated_words.len(), 3);
    }

    #[test]
    fn test_complex() {
        let mut dict = Dictionary::gaddag();

        dict.insert("CAN");
        dict.insert("ANE");
        dict.insert("AH");
        dict.insert("BAN");
        dict.insert("BENCH");
        dict.insert("AD");
        dict.insert("END");
        dict.insert("ACE");
        dict.insert("ED");
        dict.insert("EDH");
        dict.insert("BED");
        dict.insert("AND");
        dict.insert("HAD");
        dict.insert("BAH");
        dict.insert("AN");
        dict.insert("BAD");
        dict.insert("BA");
        dict.insert("DE");
        dict.insert("BACKBENCH");
        dict.insert("AB");
        dict.insert("ANA");
        dict.insert("AE");
        dict.insert("BE");
        dict.insert("CAD");
        dict.insert("CAB");
        dict.insert("BEN");

        let mut rack: HashMap<char, u8> = HashMap::new();
        rack.insert('B', 1);
        rack.insert('A', 1);
        rack.insert('C', 1);
        rack.insert('K', 1);
        rack.insert('E', 1);
        rack.insert('N', 1);
        rack.insert('H', 1);
        rack.insert('D', 1);
        rack.insert('G', 1);

        let mut board = ScrabbleBoard::new(&dict);
        board.place_tile((0, 0), 'A').unwrap();
        board.place_tile((0, 6), 'B').unwrap();
        board.place_tile((0, 7), 'E').unwrap();
        board.place_tile((0, 9), 'C').unwrap();
        board.place_tile((0, 13), 'D').unwrap();
        // anchor for BACKBENCH
        board.place_tile((1, 2), 'D').unwrap();

        let mut generated_words = HashSet::new();
        let anchors = board.get_anchors();
        // remove board cross checks
        board.cross_checks = vec![vec![None; board::GRID_SIZE]; board::GRID_SIZE];
        for anchor in anchors {
            println!("Anchor: {:?}", anchor);
            generated_words.extend(dict.find_plays(&board, &anchor, &rack));
        }

        // convert to HashSet with no duplicates
        let generated_words_set: HashSet<String> = generated_words.iter().cloned().collect();
        println!("Generated words: {:?}", generated_words_set);

        assert!(generated_words_set.contains(&"ANE".to_string())); // *
        assert!(generated_words_set.contains(&"CAN".to_string())); // *
        assert!(generated_words_set.contains(&"AH".to_string())); // *
        assert!(generated_words_set.contains(&"BAN".to_string())); // *
        assert!(generated_words_set.contains(&"BENCH".to_string())); // *
        assert!(generated_words_set.contains(&"AD".to_string())); // *
        assert!(generated_words_set.contains(&"END".to_string())); //
        assert!(generated_words_set.contains(&"ACE".to_string())); //
        assert!(generated_words_set.contains(&"ED".to_string())); //
        assert!(generated_words_set.contains(&"EDH".to_string())); //
        assert!(generated_words_set.contains(&"AN".to_string())); //
        assert!(generated_words_set.contains(&"BED".to_string())); //
        assert!(generated_words_set.contains(&"AND".to_string())); //
        assert!(generated_words_set.contains(&"HAD".to_string())); //
        assert!(generated_words_set.contains(&"BAH".to_string())); //
        assert!(generated_words_set.contains(&"BAD".to_string())); //
        assert!(generated_words_set.contains(&"BA".to_string())); //
        assert!(generated_words_set.contains(&"DE".to_string())); //
        assert!(generated_words_set.contains(&"BACKBENCH".to_string())); //
        assert!(generated_words_set.contains(&"AB".to_string())); //
        assert!(generated_words_set.contains(&"ANA".to_string())); //
        assert!(generated_words_set.contains(&"AE".to_string())); //
        assert!(generated_words_set.contains(&"BE".to_string())); //
        assert!(generated_words_set.contains(&"CAD".to_string())); //
        assert!(generated_words_set.contains(&"CAB".to_string())); //
        assert!(generated_words_set.contains(&"BEN".to_string())); //

        assert_eq!(generated_words_set.len(), 26);
    }

    #[test]
    fn test_space_in_between() {
        let mut dict = Dictionary::gaddag();
        dict.insert("HEY");
        let mut rack: HashMap<char, u8> = HashMap::new();
        rack.insert('E', 1);

        let mut board = ScrabbleBoard::new(&dict);
        board.place_tile((5, 4), 'H').unwrap();
        board.place_tile((5, 6), 'Y').unwrap();
        let anchor: board::BoardPosition = (5, 5);

        let generated_words = dict.find_plays(&board, &anchor, &rack);
        println!("Generated words: {:?}", generated_words);

        assert!(generated_words.contains(&"HEY".to_string()));
        assert_eq!(generated_words.len(), 1);
    }

    #[test]
    fn test_isolated_with_cross_check() {
        let mut dict = Dictionary::gaddag();
        dict.insert("HEY");
        let mut rack: HashMap<char, u8> = HashMap::new();
        rack.insert('Y', 1);
        rack.insert('E', 1);
        rack.insert('H', 1);

        let mut board = ScrabbleBoard::new(&dict);
        board.cross_checks[5][5] = Some(vec!['H', 'E']);
        let anchor: board::BoardPosition = (5, 5);

        let generated_words = dict.find_plays(&board, &anchor, &rack);
        println!("Generated words: {:?}", generated_words);

        assert!(generated_words.contains(&"HEY".to_string()));
        assert_eq!(generated_words.len(), 2);
    }

    #[test]
    fn test_sides() {
        let mut dict = Dictionary::gaddag();
        dict.insert("ON");
        let mut rack: HashMap<char, u8> = HashMap::new();
        rack.insert('O', 1);
        rack.insert('N', 1);

        let mut board = ScrabbleBoard::new(&dict);
        board.place_tile((0, 1), 'N').unwrap();
        board.place_tile((board::GRID_SIZE - 1, 1), 'N').unwrap();
        board.place_tile((0, board::GRID_SIZE - 2), 'O').unwrap();
        board.place_tile((board::GRID_SIZE - 1, board::GRID_SIZE - 2), 'O').unwrap();

        let anchor: board::BoardPosition = (0, 0);
        let generated_words = dict.find_plays(&board, &anchor, &rack);
        println!("Generated words: {:?}", generated_words);
        assert!(generated_words.contains(&"ON".to_string()));
        assert_eq!(generated_words.len(), 1);

        let anchor: board::BoardPosition = (board::GRID_SIZE - 1, 0);
        let generated_words = dict.find_plays(&board, &anchor, &rack);
        println!("Generated words: {:?}", generated_words);
        assert!(generated_words.contains(&"ON".to_string()));
        assert_eq!(generated_words.len(), 1);

        let anchor: board::BoardPosition = (0, board::GRID_SIZE - 1);
        let generated_words = dict.find_plays(&board, &anchor, &rack);
        println!("Generated words: {:?}", generated_words);
        assert!(generated_words.contains(&"ON".to_string()));
        assert_eq!(generated_words.len(), 1);

        let anchor: board::BoardPosition = (board::GRID_SIZE - 1, board::GRID_SIZE - 1);
        let generated_words = dict.find_plays(&board, &anchor, &rack);
        println!("Generated words: {:?}", generated_words);
        assert!(generated_words.contains(&"ON".to_string()));
        assert_eq!(generated_words.len(), 1);
    }

    #[test]
    fn test_he_she() {
        let mut dict = Dictionary::gaddag();
        dict.insert("HE");
        dict.insert("SHE");

        let mut rack: HashMap<char, u8> = HashMap::new();
        rack.insert('S', 1);
        rack.insert('H', 1);
        rack.insert('E', 1);

        let mut board = ScrabbleBoard::new(&dict);
        board.place_tile((0, 2), 'E').unwrap();

        let anchor: board::BoardPosition = (0, 1);

        let generated_words = dict.find_plays(&board, &anchor, &rack);
        assert!(generated_words.contains(&"HE".to_string()));
        assert!(generated_words.contains(&"SHE".to_string()));
        assert_eq!(generated_words.len(), 2);

        println!();
        board.place_tile((0, 1), 'E').unwrap();
        let anchor: board::BoardPosition = (0, 0);
        let generated_words = dict.find_plays(&board, &anchor, &rack);

        assert!(generated_words.contains(&"HE".to_string()));
        assert_eq!(generated_words.len(), 1);
    }

    #[test]
    fn test_hee() {
        let mut dict = Dictionary::gaddag();
        dict.insert("HE");
        dict.insert("HEE");

        let mut rack: HashMap<char, u8> = HashMap::new();
        rack.insert('H', 1);
        rack.insert('E', 1);

        let mut board = ScrabbleBoard::new(&dict);
        board.place_tile((5, 5), 'E').unwrap();
        board.place_tile((5, 6), 'E').unwrap();

        let anchor: board::BoardPosition = (5, 4);

        let generated_words = dict.find_plays(&board, &anchor, &rack);

        assert!(!generated_words.contains(&"HE".to_string()));
        assert!(generated_words.contains(&"HEE".to_string()));
        assert_eq!(generated_words.len(), 1);
    }
}
 */
