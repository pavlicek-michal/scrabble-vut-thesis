pub mod dictionary;
pub mod trie;
pub mod dawg;
pub mod gaddag;
pub mod char_utils;
pub mod board;
pub mod notation;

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
    let mut board = ScrabbleBoard::new(&dict);
    let mut rack = vec!['H', 'E', 'L', 'L', 'O'];
    let mut anchor: board::BoardPosition = (5, 5);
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