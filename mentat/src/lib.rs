pub mod dictionary;
pub mod trie;
pub mod dawg;
pub mod gaddag;
pub mod char_utils;
pub mod board;
pub mod notation;

use std::collections::HashMap;
use std::error::Error;
use std::fs;

use gaddag::GADDAGNode;
// use gaddag::GADDAGNode;
use dictionary::Dictionary;
use board::ScrabbleBoard;

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    if false {
        let dict_file = fs::read_to_string(config.dict_path)?;
        let mut dictionary = Dictionary::gaddag();
        
        for word in dict_file.lines() {
            // word to uppercase
            let word = word.to_uppercase();

            dictionary.insert(word.as_str());
        }

        println!("The dict has {} nodes", dictionary.len());

        board::demo_scrabble_board(&dictionary);

        notation::load_game_from_file("./recorded_games/hasty_walton.gdg");

        let mut dict = Dictionary::GADDAG(GADDAGNode::new());
        dict.insert("HELLO");
    }

    let mut dict = Dictionary::gaddag();
    dict.insert("HELLO");
    dict.insert("HELLOOOO");
    dict.insert("HELL");
    dict.insert("HALO");
    let mut board = ScrabbleBoard::new(&dict);
    // HashMap with 1x E, 2x L, 1x O
    let mut rack: HashMap<char, u8> = HashMap::new();
    rack.insert('L', 2);
    rack.insert('O', 1);
    rack.insert('E', 1);
    rack.insert('A', 1);
    let mut anchor: board::BoardPosition = (5, 6);
    board.place_tile((5, 5), 'H').unwrap();
    board.place_tile((5, 8), 'L').unwrap();

    dict.find_plays(&board, &anchor, &rack);

    Ok(())
}


#[derive(Debug)]
pub struct Config {
    pub dict_path: String
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();

        let dict_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a dict file path")
        };
        
        Ok(Config {dict_path})
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn case_sensitive() {   
    }
}