//! This file contains the implementation of the Trie data structure.
//!     Each node has 39 children, one for each letter tile.
//!     The children are stored as a constant length array, which is faster than using a HashMap.

use std::collections::HashMap;

use crate::{
    board::{BoardPosition, Direction, ScrabbleBoard, GRID_SIZE},
    char_utils,
};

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
                None, None, None, None, None, None, None, None, None, None,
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
        for i in 1..(word.len() + 1) {
            let mut first_half = String::new();
            let mut second_half = String::new();
            for (j, chr) in word.chars().enumerate() {
                if j < i {
                    first_half.push(chr);
                } else {
                    second_half.push(chr);
                }
            }
            let final_word = format!(
                "{}*{}",
                first_half.chars().rev().collect::<String>(),
                second_half
            );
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
            curr_node = self.children[char_utils::char_to_index('*')]
                .as_ref()
                .unwrap()
        }

        while word_index < word.chars().count() {
            let chr: char = word.chars().nth(word_index).unwrap();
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

    fn update_rack(rack: &HashMap<char, u8>, letter: char) -> HashMap<char, u8> {
        let mut new_rack = rack.clone();
        if let Some(&count) = new_rack.get(&letter) {
            if count == 1 {
                new_rack.remove(&letter);
            } else {
                new_rack.insert(letter, count - 1);
            }
        }
        new_rack
    }

    pub fn find_plays(
        &self,
        board: &ScrabbleBoard,
        anchor: &BoardPosition,
        rack: &HashMap<char, u8>,
    ) -> Vec<String> {
        let mut generated_words = Vec::new();
        let mut curr_node = self;
        let mut word_prefix = String::new();

        println!("Anchor: {:?}", anchor);

        // Case 1: There is a letter to the left of the anchor.
        if anchor.1 > 0 && board.grid[anchor.0][anchor.1 - 1].is_some() {
            let mut column = anchor.1;
            while column > 0 {
                if let Some(letter) = board.grid[anchor.0][column - 1] {
                    let index = char_utils::char_to_index(letter);
                    curr_node = curr_node.children[index]
                        .as_ref()
                        .expect("The word should not be on board as it is not in the dictionary");
                    word_prefix.insert(0, letter);
                    column -= 1;
                } else {
                    break;
                }
            }
        }
        // Case 2: There is a letter to the right.
        else if board.grid[anchor.0][anchor.1 + 1].is_some() {
            let mut curr_column = anchor.1;
            let mut max_length = 2;
            while curr_column > 0 && board.grid[anchor.0][curr_column - 1].is_none() {
                curr_column -= 1;
                max_length += 1;
            }
            let next_letter = board.grid[anchor.0][anchor.1 + 1]
                .expect("If this happens then some black magic just happened...");
            println!("Next letter: {}, max length: {}", next_letter, max_length);
            curr_node = curr_node.children[char_utils::char_to_index(next_letter)]
                .as_ref()
                .unwrap();
            generated_words.extend(curr_node.generate_prefixes(
                rack,
                max_length,
                &mut next_letter.to_string(),
                board,
                anchor,
                self,
                anchor,
            ));
        }
        // Case 3: The anchor is isolated (a "loner").
        else {
            for (letter, _) in rack.iter() {
                if let Some(child) = curr_node.children[char_utils::char_to_index(*letter)].as_ref()
                {
                    // if there is cross check at this position on the board
                    if let Some(cross_checks) = &board.cross_checks[anchor.0][anchor.1] {
                        let mut letter_valid = false;
                        for cross_check in cross_checks {
                            if letter == cross_check {
                                letter_valid = true;
                                break;
                            }
                        }

                        if !letter_valid {
                            continue;
                        }
                    }

                    let initial_letter = letter.to_string();
                    let new_rack = Self::update_rack(rack, *letter);
                    let mut curr_column = anchor.1;
                    let mut max_length = 1;
                    while curr_column > 0 && board.grid[anchor.0][curr_column - 1].is_none() {
                        curr_column -= 1;
                        max_length += 1;
                    }

                    generated_words.extend(child.generate_prefixes(
                        &new_rack,
                        max_length,
                        &mut initial_letter.clone(),
                        board,
                        anchor,
                        self,
                        anchor,
                    ));
                }
            }
            return generated_words;
        }

        // Divider read '*' from the GADDAG.
        if let Some(child) = curr_node.children[char_utils::char_to_index('*')].as_ref() {
            // Generate the right-hand side (suffixes).
            generated_words.extend(child.generate_suffixes(
                self,
                board,
                rack,
                anchor,
                &mut word_prefix,
                &Vec::new(),
            ));
        }

        generated_words
    }

    pub fn generate_prefixes(
        &self,
        rack: &HashMap<char, u8>,
        max_length: u8,
        prefix_so_far: &mut String,
        board: &ScrabbleBoard,
        anchor: &BoardPosition,
        root: &GADDAGNode,
        curr_position: &BoardPosition,
    ) -> Vec<String> {
        // print all important
        println!("Current position: {:?}", curr_position);
        println!("Current prefix: {:?}", prefix_so_far);
        println!("Current rack: {:?}", rack);
        println!("Anchor: {:?}", anchor);

        let mut generated_words = Vec::new();

        // Try every letter in the rack.
        for (letter, _) in rack.iter() {
            if let Some(child) = self.children[char_utils::char_to_index(*letter)].as_ref() {
                println!("Letter: {}", letter);
                // if there is cross check at this position on the board
                if let Some(cross_checks) = &board.cross_checks[curr_position.0][curr_position.1] {
                    let mut letter_valid = false;
                    for cross_check in cross_checks {
                        if letter == cross_check {
                            letter_valid = true;
                            break;
                        }
                    }

                    if !letter_valid {
                        continue;
                    }
                }

                let mut new_prefix = prefix_so_far.clone();
                new_prefix.insert(0, *letter);
                if prefix_so_far.len() < max_length as usize && curr_position.1 > 0 {
                    let new_rack = Self::update_rack(rack, *letter);
                    generated_words.extend(child.generate_prefixes(
                        &new_rack,
                        max_length,
                        &mut new_prefix,
                        board,
                        anchor,
                        root,
                        &(curr_position.0, curr_position.1 - 1),
                    ));
                } else if let Some(divider_node) =
                    child.children[char_utils::char_to_index('*')].as_ref()
                {
                    let new_rack = Self::update_rack(rack, *letter);
                    generated_words.extend(divider_node.generate_suffixes(
                        root,
                        board,
                        &new_rack,
                        &(anchor.0, anchor.1 + 1),
                        &mut new_prefix.clone(),
                        &Vec::new(),
                    ));
                }
            }
        }

        // If a divider exists, then use it to call suffix generation.
        if let Some(divider_node) = self.children[char_utils::char_to_index('*')].as_ref() {
            println!(
                "Calling generate_suffixes with prefix_so_far: {}",
                prefix_so_far
            );
            generated_words.extend(divider_node.generate_suffixes(
                root,
                board,
                rack,
                &(anchor.0, anchor.1 + 1),
                &mut prefix_so_far.clone(),
                &Vec::new(),
            ));
        }

        generated_words
    }

    pub fn generate_suffixes(
        &self,
        root: &GADDAGNode,
        board: &ScrabbleBoard,
        rack: &HashMap<char, u8>,
        current_pos: &BoardPosition,
        word_so_far: &mut String,
        used_rack: &Vec<char>,
    ) -> Vec<String> {
        let mut generated_words = Vec::new();

        // If the current word is in the dictionary, add it.
        if root.contains(word_so_far.as_str())
        /* && (current_pos.1 < GRID_SIZE && board.grid[current_pos.0][current_pos.1 + 1].is_none()) */
        {
            println!("-------------\nRack: {:?}", rack);
            println!("Used rack: {:?}", used_rack);
            println!("Found word: {} at position\n-------------", word_so_far);
            generated_words.push(word_so_far.clone());
        } else if (root.contains(word_so_far.as_str())) {
            println!("word_so_far: {}", word_so_far);
            println!("current_pos: {:?}", current_pos);
            println!(
                "board[current_pos.0][current_pos.1]: {:?}",
                board.grid[current_pos.0][current_pos.1]
            );
        }

        // Depending on the board square at current_pos, either extend by reading a tile
        // or by trying letters from the rack.
        if current_pos.0 < GRID_SIZE && current_pos.1 < GRID_SIZE {
            match board.grid[current_pos.0][current_pos.1] {
                Some(letter) => {
                    let index = char_utils::char_to_index(letter);
                    if let Some(child) = self.children[index].as_ref() {
                        let mut new_word = word_so_far.clone();
                        new_word.push(letter);
                        generated_words.extend(child.generate_suffixes(
                            root,
                            board,
                            rack,
                            &(current_pos.0, current_pos.1 + 1),
                            &mut new_word,
                            used_rack,
                        ));
                    }
                }
                None => {
                    for (letter, _) in rack.iter() {
                        if let Some(child) =
                            self.children[char_utils::char_to_index(*letter)].as_ref()
                        {
                            // if there is cross check at this position on the board
                            if let Some(cross_checks) =
                                &board.cross_checks[current_pos.0][current_pos.1]
                            {
                                let mut letter_valid = false;
                                for cross_check in cross_checks {
                                    if letter == cross_check {
                                        letter_valid = true;
                                        break;
                                    }
                                }

                                if !letter_valid {
                                    continue;
                                }
                            }

                            let mut new_word = word_so_far.clone();
                            new_word.push(*letter);
                            let mut new_used = used_rack.clone();
                            new_used.push(*letter);
                            let new_rack = Self::update_rack(rack, *letter);
                            generated_words.extend(child.generate_suffixes(
                                root,
                                board,
                                &new_rack,
                                &(current_pos.0, current_pos.1 + 1),
                                &mut new_word,
                                &new_used,
                            ));
                        }
                    }
                }
            }
        }

        generated_words
    }
}
