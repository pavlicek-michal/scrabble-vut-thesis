//! This file contains the implementation of the Trie data structure.
//!     Each node has 39 children, one for each letter tile.
//!     The children are stored as a constant length array, which is faster than using a HashMap.

use std::collections::HashMap;

use crate::{board::{BoardPosition, Direction, ScrabbleBoard}, char_utils};

/* Inspiration: https://dev.to/timclicks/two-trie-implementations-in-rust-ones-super-fast-2f3m */
#[derive(Debug, Clone)]
pub struct GADDAGNode {
    /*
        Each node has 39 children, one for each letter tile.
        24 of them corresponds to English alphabet (without W and Q),
        and 15 is from the Czech alphabet.
    */
    pub children: [Option<Box<GADDAGNode>>; char_utils::NUM_LETTERS],
    pub is_word: bool,
    pub has_children: bool,
    pub unused_pointers: usize,
}

impl GADDAGNode {
    pub fn new() -> Self {
        GADDAGNode {
            children: [
                // A,    B,    C,    D,    E,    F,    G,    H,    I,    J,
                None, None, None, None, None, None, None, None, None, None, 
                // K,    L,    M,    N,    O,    P,    R,    S,    T,    U,
                None, None, None, None, None, None, None, None, None, None,
                // V,    X,    Y,    Z,    Á     Č     Ď     É,    Ě,    Í, 
                None, None, None, None, None, None, None, None, None, None, 
                // Ň,    Ó,    Ř,    Š,    Ť,    Ů,    Ú,    Ý,    Ž,    *
                None, None, None, None, None, None, None, None, None, None
            ],
            is_word: false,
            has_children: false,
            unused_pointers: char_utils::NUM_LETTERS,
        }
    }

    pub fn find_states(&self, states: &mut Vec<GADDAGNode>, find_final: bool) {
        if self.is_word == find_final {
            states.push(self.clone());
        }

        for child in self.children.iter() {
            if let Some(child) = child {
                child.find_states(states, find_final);
            }
        }
    }

    pub fn insert(&mut self, word: &str) {
        // generates all word variations for gaddag
        for i in 1..(word.len()+1) {
            let mut first_half = String::new();
            let mut second_half = String::new();
            for (j, chr) in word.chars().enumerate() {
                if j < i {
                    first_half.push(chr);
                } else {
                    second_half.push(chr);
                }
            }
            let final_word = format!("{}*{}", first_half.chars().rev().collect::<String>(), second_half);
            self._insert(&final_word);
        }
        
        // for contains test, star first will never be found by word generation algorithm
        self._insert(format!("*{}", word).as_str());
    }

    fn _insert(&mut self, word: &str) {
        let mut curr_node: &mut GADDAGNode = self;

        for chr in word.chars() {
            let index = char_utils::char_to_index(chr);
            if curr_node.children[index].is_none() {
                curr_node.children[index] = Some(Box::new(GADDAGNode::new()));
                curr_node.unused_pointers -= 1;
            }
            curr_node.has_children = true;
            curr_node = curr_node.children[index].as_mut().unwrap();
        }

        curr_node.is_word = true;
    }

    pub fn contains(self: &GADDAGNode, word: &str) -> bool {
        if word.chars().count() <= 1 {
            return false;
        }

        let mut word_index: usize = 0;
        let mut curr_node: &GADDAGNode = self;
        if !word.contains("*") {
            curr_node = self.children[char_utils::char_to_index('*')].as_ref().unwrap()
        }


        while word_index < word.chars().count() {
            let chr: char = word.chars().nth(word_index).unwrap();
            println!("chr: {}", chr);
            let index: usize = char_utils::char_to_index(chr);

            if curr_node.children[index].is_none() {
                return false;
            }

            curr_node = curr_node.children[index].as_ref().unwrap();
            
            word_index += 1;
        }

        curr_node.is_word
    }

    pub fn len(&self) -> usize {
        let mut len: usize = 0;
        for child in self.children.iter() {
            if let Some(child) = child {
                len += child.len();
            }
        }

        len + 1
    }
    
    pub fn print_all_words(self: &GADDAGNode, word: String, depth: usize) {
        let mut word = word.clone();

        for (index, child) in self.children.iter().enumerate() {
            if let Some(child) = child {
                word.push_str(&char_utils::index_to_char(index).to_string());
                if child.is_word {
                    println!("{}", word);
                }
                child.print_all_words(word.clone(), depth + 1);
                word.pop();
            }
        }
    }

    pub fn print_trie_visual(&self, level: usize) {
        for (index, child) in self.children.iter().enumerate() {
            if let Some(child) = child {
                let chr = char_utils::index_to_char(index);
                let indentation = "  ".repeat(level);
                
                if child.is_word {
                    println!("{}|-- {} (EOW)", indentation, chr);
                } else {
                    println!("{}|-- {}", indentation, chr);
                }
                
                child.print_trie_visual(level + 1);
            }
        }
    }

    pub fn find_plays(&self, board: &ScrabbleBoard, anchor: &BoardPosition, rack: &HashMap<char, u8>) {
        // read and traverse left of anchor
        // look left for the placed letter
        let letter = board.grid[anchor.0][anchor.1 - 1].unwrap();
        let index = char_utils::char_to_index(letter);
        let mut curr_node = self;
        let mut word_prefix = String::new();
        if curr_node.children[index].is_some() {
            let child = curr_node.children[index].as_ref().unwrap(); // TODO: Error handling
            word_prefix.push(letter);
            curr_node = child;

            println!("Letter: {}, word_prefix: {}", letter, word_prefix);
        } 

        // Divider read * from GADDAG
        curr_node = curr_node.children[char_utils::char_to_index('*')].as_ref().unwrap();


        // Generating right side of words
        curr_node.generate_words(self, board, rack, anchor, anchor, &mut word_prefix, &Vec::new(), "right");
    }

    pub fn generate_words(&self, root: &GADDAGNode, board: &ScrabbleBoard, rack: &HashMap<char, u8>, anchor: &BoardPosition, current_pos: &BoardPosition, word_so_far: &mut String, used_rack: &Vec<char>, direction: &str) {
        println!("Word so far: {}, Used rack: {:?}", word_so_far, used_rack);

        if root.contains(word_so_far.as_str()) {
            println!("-------------\nFound word: {}\n-------------", word_so_far);
        }

        let mut curr_node: &GADDAGNode = self;

        // check what is on the current grid position
        match board.grid[current_pos.0][current_pos.1] {
            Some(letter) => {
                // read the letter, update curr and call generate_words
                let index = char_utils::char_to_index(letter);
                if curr_node.children[index].is_some() {
                    let child = curr_node.children[index].as_ref().unwrap();
                    curr_node = child;
                    word_so_far.push(letter);

                    println!("USED LETTER {} from board", letter);

                    child.generate_words(root, board, rack, anchor, &(current_pos.0, current_pos.1+1), word_so_far, used_rack, "right");
                }

                return;
            },
            None => {
                // check what can be placed at this position
                for (letter, &count) in rack.iter() {
                    let index = char_utils::char_to_index(*letter);
                    if curr_node.children[index].is_some() {
                        // Option<Box<GADDAGNode>>
                        let child = curr_node.children[index].as_ref().unwrap();
                        let mut new_word_so_far = word_so_far.clone();
                        new_word_so_far.push(*letter);

                        // reduce rack
                        let mut new_used_rack = used_rack.clone();
                        new_used_rack.push(*letter);
                        let mut new_rack = rack.clone();
                        let mut new_count = count.clone();
                        new_count -= 1;
                        if new_count == 0 {
                            new_rack.remove(letter);
                        } else {
                            new_rack.insert(*letter, new_count);
                        }
        
                        println!("Letter: {}, word_so_far: {}", letter, word_so_far);
                        child.generate_words(root, board, &new_rack, anchor, &(current_pos.0, current_pos.1+1), &mut new_word_so_far, &new_used_rack, "left");
                    }
                }
            }
        };
    }
}

