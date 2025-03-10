use std::{collections::HashSet, hash::Hash};

use crate::trie::TrieNode;

type Board = [[Option<char>; 15]; 15];

pub struct ScrabbleBoard {
    grid: Board,
}

type Coords = (usize, usize);

impl ScrabbleBoard {
    pub fn new() -> Self {
        ScrabbleBoard {
            grid: [[None; 15]; 15],
        }
    }

    pub fn place_tile(&mut self, (row, col): Coords, tile: char) -> Result<(), &'static str> {
        if row >= 15 || col >= 15 {
            return Err("Position out of bounds");
        }
        if self.grid[row][col].is_some() {
            return Err("Square already occupied");
        }
        self.grid[row][col] = Some(tile);
        Ok(())
    }

    fn display(&self) {
        for row in 0..15 {
            for col in 0..15 {
                match self.grid[row][col] {
                    Some(tile) => print!(" {} ", tile),
                    None => print!(" . "),
                }
            }
            println!();
        }
    }

    // removes from array of letters the specified letters
    // TODO: Create tests
    fn remove(&self, letters: &str, to_remove: &str) -> String {
        let mut new_letters = String::new();
        for c in letters.chars() {
            if !to_remove.contains(c) {
                new_letters.push(c);
            }
        }
        new_letters
    }

    /// Finds all words in dictionary that can be made from the given rack
    /// TODO: Finish
    pub fn find_words(&self, rack: &str, dict: &TrieNode) -> Vec<String> {
        let mut words = vec![];

        // for each letter
        let mut word = String::new();
        for a in rack.chars() {
            for b in rack.chars() {
                word = format!("{}{}", a, b);
                if dict.contains(&word) {
                    words.push(word.clone());
                }
            }
        }

        words        
    }

    /// Finds all anchors (tiles adjacent to placed open squares) on the board
    /// TODO: Could be optimized by having a board field "anchors" that is only updated on tile addition
    pub fn find_anchors(&self) -> HashSet<Coords> {
        let mut anchors: HashSet<Coords> = HashSet::new();

        for row in 0..15 {
            for col in 0..15 {
                if self.grid[row][col].is_some() {
                    continue;
                }

                if row > 0 {
                    if self.grid[row-1][col].is_some() {
                        anchors.insert((row, col));
                        continue;
                    }
                } 
                
                if row < 14 {
                    if self.grid[row+1][col].is_some() {
                        anchors.insert((row, col));
                        continue;
                    }
                }
                
                if col > 0 {
                    if self.grid[row][col-1].is_some() {
                        anchors.insert((row, col));
                        continue;
                    }
                }
                
                if col < 14 {
                    if self.grid[row][col+1].is_some() {
                        anchors.insert((row, col));
                        continue;
                    }
                }
            }
        }

        anchors
    }

    pub fn find_cross_check_squares(&self) -> Vec<Coords> {
        let mut cross_check_squares: Vec<Coords> = Vec::new();

        cross_check_squares
    }
}

pub fn board_test(dict: &TrieNode) {
    let mut board = ScrabbleBoard::new();

    board.place_tile((0, 0), 'A').unwrap();
    board.place_tile((0, 1), 'B').unwrap();
    board.place_tile((0, 2), 'B').unwrap();

    println!("Scrabble Board:");
    board.display();

    match board.place_tile((7, 7), 'A') {
        Ok(()) => println!("Tile placed successfully"),
        Err(e) => println!("Error: {}", e),
    }

    let words = board.find_words("DOSTALS", dict);
    println!("Words found: {:?}", words);

    let new_rack = board.remove("DOSTALS", "DO");
    println!("New rack: {}", new_rack);

    let anchors = board.find_anchors();
    println!("Anchors: {:?}", anchors);
}