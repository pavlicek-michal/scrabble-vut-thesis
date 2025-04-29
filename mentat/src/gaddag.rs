//! This file contains the implementation of the Trie data structure.
//!     Each node has 39 children, one for each letter tile.
//!     The children are stored as a constant length array, which is faster than using a HashMap.

use std::collections::HashMap;

use crate::{
    board::{BoardPosition, GRID_SIZE},
    board::{ScrabbleBoard, Tile},
    char_utils,
};

pub type JokerPositions = Vec<BoardPosition>;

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
                // Ň,    Ó,    Ř,    Š,    Ť,    Ů,    Ú,    Ý,    Ž,    W
                None, None, None, None, None, None, None, None, None, None, None,
                None, // Q,    *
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
        for i in 1..(word.chars().count() + 1) {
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
            curr_node = match self.children[char_utils::char_to_index('*')].as_ref() {
                Some(node) => node,
                None => return false,
            }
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

    fn get_prefix(&self, board: &ScrabbleBoard, pos: BoardPosition) -> (String, (u8, u8)) {
        // either returns tiles already on board or number of empty squares
        let mut prefix = String::new();
        let mut max_size = 0;
        let mut min_size = 0;

        let row = pos.0;
        let mut col = pos.1;
        let mut tile = &board.grid[row][col];

        loop {
            match tile {
                Tile::Anchor(_) => {
                    // we don't need to check further because prefix can't contain an anchor
                    return (prefix, (min_size, max_size));
                }
                Tile::LetterSquare(letter) => {
                    prefix.insert(0, *letter);
                    max_size += 1;
                    min_size = max_size;
                }
                Tile::EmptySquare => {
                    if min_size != 0 {
                        return (prefix, (min_size, max_size));
                    }
                    max_size += 1;
                }
            }
            if col == 0 {
                break;
            }
            col -= 1;
            tile = &board.grid[row][col];
        }

        (prefix, (min_size, max_size))
    }

    fn update_rack(&self, mut rack: HashMap<char, usize>, letter: char) -> HashMap<char, usize> {
        if let Some(count) = rack.get_mut(&letter) {
            *count -= 1;
            if *count == 0 {
                rack.remove(&letter);
            }
        }

        rack
    }

    pub fn row_plays(
        &self,
        rack: &HashMap<char, usize>,
        board: &ScrabbleBoard,
        row: usize,
    ) -> Vec<(String, BoardPosition, JokerPositions)> {
        // function heavily inspired from Udacity "Design of Computer Programs" https://learn.udacity.com/courses/cs212
        let mut plays: Vec<(String, BoardPosition, JokerPositions)> = vec![];

        'outer: for col in 0..GRID_SIZE {
            if let Tile::Anchor(_) = &board.grid[row][col] {
                let (prefix, length_allowed) = if col > 0 {
                    self.get_prefix(board, (row, col - 1))
                } else {
                    ("".to_string(), (0, 0))
                };

                if length_allowed.0 != 0 {
                    // two options:
                    //  1) there is nothing following the anchor
                    //  2) there is a letter after the anchor
                    // these should be the same. In both cases the mandatory prefix
                    // is read and the anchor position is sent to add_suffixes

                    // there is some mandatory prefix from board
                    // read the prefix by GADDAG
                    let mut curr_node = self;
                    for letter in prefix.chars().rev() {
                        let index = char_utils::char_to_index(letter);
                        if curr_node.children[index].is_some() {
                            curr_node = curr_node.children[index].as_ref().unwrap();
                        } else {
                            // no need to continue
                            continue 'outer;
                        }
                    }

                    let mut notation_word = String::new();
                    for letter in prefix.chars() {
                        // add all prefix in lowercase
                        notation_word.push(letter.to_lowercase().next().unwrap());
                    }
                    if let Some(suffix_node) =
                        curr_node.children[char_utils::char_to_index('*')].as_ref()
                    {
                        // we found a suffix node, so we can generate all possible words
                        let new_rack = rack.clone();
                        suffix_node.add_suffixes(
                            &mut plays,
                            board,
                            &new_rack,
                            (row, col),
                            &prefix,
                            (row, col - prefix.chars().count()),
                            true,
                            &notation_word,
                            vec![],
                        );
                    }
                } else {
                    // all possible prefixes have to be generated
                    // two options:
                    // 1) there is nothing following the anchor
                    // 2) there is a letter after the anchor

                    let curr_node = self;
                    if col > 0 {
                        curr_node.generate_prefixes(
                            board,
                            &mut rack.clone(),
                            (row, col - 1),
                            String::new(),
                            (row, col),
                            &mut plays,
                            vec![],
                        );
                    }

                    // TODO: Add call with no prefix, just reading the star
                    // read star
                    match curr_node.children[char_utils::char_to_index('*')].as_ref() {
                        Some(next_node) => {
                            next_node.add_suffixes(
                                &mut plays,
                                board,
                                &mut rack.clone(),
                                (row, col),
                                &String::new(),
                                (row, col),
                                true,
                                &String::new(),
                                vec![],
                            );
                        }
                        None => {}
                    };
                }
            }
        }

        plays
    }

    fn process_letters(
        &self,
        board: &ScrabbleBoard,
        rack: &mut HashMap<char, usize>,
        pos: BoardPosition,
        prefix_so_far: String,
        anchor: BoardPosition,
        plays: &mut Vec<(String, BoardPosition, JokerPositions)>,
        joker_positions: JokerPositions,
    ) {
        for letter in rack.keys() {
            // * in rack means it's a joker.
            // therefore try every letter in place of it
            if *letter == '*' {
                for c in char_utils::LETTERS {
                    if c == '*' {
                        continue;
                    }

                    let index = char_utils::char_to_index(c);
                    if let Some(next_node) = self.children[index].as_ref() {
                        let mut new_prefix_so_far = prefix_so_far.clone();
                        new_prefix_so_far.insert(0, c);
                        let mut new_rack = rack.clone();
                        new_rack = self.update_rack(new_rack, *letter);
                        let mut new_joker_positions = joker_positions.clone();
                        new_joker_positions.push(pos);

                        if let Some(suffix_node) =
                            next_node.children[char_utils::char_to_index('*')].as_ref()
                        {
                            suffix_node.add_suffixes(
                                plays,
                                board,
                                &new_rack,
                                (anchor.0, anchor.1),
                                &new_prefix_so_far,
                                (anchor.0, pos.1),
                                false,
                                &new_prefix_so_far.clone(),
                                new_joker_positions.clone(),
                            );
                        }

                        if pos.1 > 0 {
                            next_node.generate_prefixes(
                                board,
                                &mut new_rack,
                                (pos.0, pos.1 - 1),
                                new_prefix_so_far,
                                anchor,
                                plays,
                                new_joker_positions.clone(),
                            );
                        }
                    }
                }
                continue;
            }

            let index = char_utils::char_to_index(*letter);

            if let Some(next_node) = self.children[index].as_ref() {
                let mut new_prefix_so_far = prefix_so_far.clone();
                new_prefix_so_far.insert(0, *letter);
                let mut new_rack = rack.clone();
                new_rack = self.update_rack(new_rack, *letter);

                if let Some(suffix_node) =
                    next_node.children[char_utils::char_to_index('*')].as_ref()
                {
                    suffix_node.add_suffixes(
                        plays,
                        board,
                        &new_rack,
                        (anchor.0, anchor.1),
                        &new_prefix_so_far,
                        (anchor.0, pos.1),
                        false,
                        &new_prefix_so_far.clone(),
                        joker_positions.clone(),
                    );
                }

                if pos.1 > 0 {
                    next_node.generate_prefixes(
                        board,
                        &mut new_rack,
                        (pos.0, pos.1 - 1),
                        new_prefix_so_far,
                        anchor,
                        plays,
                        joker_positions.clone(),
                    );
                }
            }
        }
    }

    // this function tries to walk the GADDAG and call add_suffixes each time it encounters *
    fn generate_prefixes(
        &self,
        board: &ScrabbleBoard,
        rack: &mut HashMap<char, usize>,
        pos: BoardPosition,
        prefix_so_far: String,
        anchor: BoardPosition,
        plays: &mut Vec<(String, BoardPosition, JokerPositions)>,
        joker_positions: JokerPositions,
    ) {
        let tile = &board.grid[pos.0][pos.1];
        match tile {
            Tile::Anchor(_) => {
                return;
            }
            Tile::LetterSquare(_) => {
                return;
            }
            Tile::EmptySquare => {
                self.process_letters(
                    board,
                    rack,
                    pos,
                    prefix_so_far,
                    anchor,
                    plays,
                    joker_positions.clone(),
                );
            }
        }
    }

    fn check_word_valid(
        &self,
        word_so_far: &String,
        start_pos: BoardPosition,
        results: &mut Vec<(String, (usize, usize), JokerPositions)>,
        anchored: bool,
        board: &ScrabbleBoard,
        pos: BoardPosition,
        notation_word: &String,
        joker_positions: JokerPositions,
    ) {
        if anchored && self.is_word {
            let mut right_empty = true;
            if pos.1 < GRID_SIZE {
                if let Tile::LetterSquare(_) = &board.grid[pos.0][pos.1] {
                    right_empty = false;
                }
            }
            if right_empty {
                results.push((
                    notation_word.clone(),
                    (start_pos.0, start_pos.1),
                    joker_positions.clone(),
                ));
            }
        }
    }

    fn add_suffixes(
        &self,
        results: &mut Vec<(String, (usize, usize), JokerPositions)>,
        board: &ScrabbleBoard,
        rack: &HashMap<char, usize>,
        pos: BoardPosition,
        word_so_far: &String,
        start_pos: BoardPosition,
        anchored: bool,
        notation_word: &String,
        joker_positions: JokerPositions,
    ) {
        if pos.1 >= GRID_SIZE {
            return;
        }

        // Inspired by Udacity "Design of Computer Programs" https://learn.udacity.com/courses/cs212
        let tile = &board.grid[pos.0][pos.1];
        match tile {
            Tile::Anchor(allowed_chars_opt) => {
                // try every allowed char, which also must be in rack
                if let Some(allowed_chars) = allowed_chars_opt {
                    for letter in allowed_chars.chars.iter() {
                        if let Some(count) = rack.get(&'*') {
                            if *count > 0 {
                                let index = char_utils::char_to_index(*letter);
                                if let Some(next_node) = self.children[index].as_ref() {
                                    let mut new_word = word_so_far.clone();
                                    new_word.push(*letter);
                                    let mut new_pos = pos.clone();
                                    new_pos.1 += 1;
                                    let mut new_joker_positions = joker_positions.clone();
                                    new_joker_positions.push(pos);

                                    let mut new_notation_word = notation_word.clone();
                                    new_notation_word.push(*letter);

                                    next_node.check_word_valid(
                                        &new_word,
                                        start_pos,
                                        results,
                                        true,
                                        board,
                                        new_pos,
                                        &new_notation_word,
                                        new_joker_positions.clone(),
                                    );

                                    next_node.add_suffixes(
                                        results,
                                        board,
                                        &self.update_rack(rack.clone(), '*'),
                                        new_pos,
                                        &new_word,
                                        start_pos,
                                        true,
                                        &new_notation_word,
                                        new_joker_positions.clone(),
                                    );
                                }
                            }
                        }

                        if let Some(count) = rack.get(letter) {
                            if *count > 0 {
                                let index = char_utils::char_to_index(*letter);
                                if let Some(next_node) = self.children[index].as_ref() {
                                    let mut new_word = word_so_far.clone();
                                    new_word.push(*letter);
                                    let mut new_pos = pos.clone();
                                    new_pos.1 += 1;

                                    let mut new_notation_word = notation_word.clone();
                                    new_notation_word.push(*letter);

                                    next_node.check_word_valid(
                                        &new_word,
                                        start_pos,
                                        results,
                                        true,
                                        board,
                                        new_pos,
                                        &new_notation_word,
                                        joker_positions.clone(),
                                    );

                                    next_node.add_suffixes(
                                        results,
                                        board,
                                        &self.update_rack(rack.clone(), *letter),
                                        new_pos,
                                        &new_word,
                                        start_pos,
                                        true,
                                        &new_notation_word,
                                        joker_positions.clone(),
                                    );
                                }
                            }
                        }
                    }
                } else {
                    // try all letters from rack (the anchor has no cross checks)
                    for letter in rack.keys() {
                        if *letter == '*' {
                            // joker
                            for c in char_utils::LETTERS {
                                if c == '*' {
                                    continue;
                                }

                                let index = char_utils::char_to_index(c);
                                if let Some(next_node) = self.children[index].as_ref() {
                                    let mut new_word = word_so_far.clone();
                                    new_word.push(c);
                                    let mut new_pos = pos.clone();
                                    new_pos.1 += 1;
                                    let mut new_joker_positions = joker_positions.clone();
                                    new_joker_positions.push(pos);

                                    let mut new_notation_word = notation_word.clone();
                                    new_notation_word.push(c);

                                    next_node.check_word_valid(
                                        &new_word,
                                        start_pos,
                                        results,
                                        true,
                                        board,
                                        new_pos,
                                        &new_notation_word,
                                        new_joker_positions.clone(),
                                    );

                                    next_node.add_suffixes(
                                        results,
                                        board,
                                        &self.update_rack(rack.clone(), *letter),
                                        new_pos,
                                        &new_word,
                                        start_pos,
                                        true,
                                        &new_notation_word,
                                        new_joker_positions.clone(),
                                    );
                                }
                            }
                        }

                        let index = char_utils::char_to_index(*letter);
                        if let Some(next_node) = self.children[index].as_ref() {
                            let mut new_word = word_so_far.clone();
                            new_word.push(*letter);
                            let mut new_pos = pos.clone();
                            new_pos.1 += 1;

                            let mut new_notation_word = notation_word.clone();
                            new_notation_word.push(*letter);

                            next_node.check_word_valid(
                                &new_word,
                                start_pos,
                                results,
                                true,
                                board,
                                new_pos,
                                &new_notation_word,
                                joker_positions.clone(),
                            );

                            next_node.add_suffixes(
                                results,
                                board,
                                &self.update_rack(rack.clone(), *letter),
                                new_pos,
                                &new_word,
                                start_pos,
                                true,
                                &new_notation_word,
                                joker_positions.clone(),
                            );
                        }
                    }
                }
            }
            Tile::LetterSquare(letter) => {
                // mandatorily try to read it
                let index = char_utils::char_to_index(*letter);
                if let Some(next_node) = self.children[index].as_ref() {
                    let mut new_word = word_so_far.clone();
                    new_word.push(*letter);
                    let mut new_pos = pos.clone();
                    new_pos.1 += 1;

                    let mut new_notation_word = notation_word.clone();
                    new_notation_word.push(letter.to_lowercase().next().unwrap());

                    next_node.check_word_valid(
                        &new_word,
                        start_pos,
                        results,
                        true,
                        board,
                        new_pos,
                        &new_notation_word,
                        joker_positions.clone(),
                    );

                    next_node.add_suffixes(
                        results,
                        board,
                        rack,
                        new_pos,
                        &new_word,
                        start_pos,
                        true,
                        &new_notation_word,
                        joker_positions.clone(),
                    );
                }
            }
            Tile::EmptySquare => {
                // try every letter from rack
                for letter in rack.keys() {
                    if *letter == '*' {
                        // joker
                        for c in char_utils::LETTERS {
                            if c == '*' {
                                continue;
                            }

                            let index = char_utils::char_to_index(c);
                            if let Some(next_node) = self.children[index].as_ref() {
                                let mut new_word = word_so_far.clone();
                                new_word.push(c);
                                let mut new_pos = pos.clone();
                                new_pos.1 += 1;
                                let mut new_joker_positions = joker_positions.clone();
                                new_joker_positions.push(pos);

                                let mut new_notation_word = notation_word.clone();
                                new_notation_word.push(c);

                                next_node.check_word_valid(
                                    &new_word,
                                    start_pos,
                                    results,
                                    true,
                                    board,
                                    new_pos,
                                    &new_notation_word,
                                    new_joker_positions.clone(),
                                );

                                next_node.add_suffixes(
                                    results,
                                    board,
                                    &self.update_rack(rack.clone(), *letter),
                                    new_pos,
                                    &new_word,
                                    start_pos,
                                    true,
                                    &new_notation_word,
                                    new_joker_positions.clone(),
                                );
                            }
                        }
                    }

                    let index = char_utils::char_to_index(*letter);
                    if let Some(next_node) = self.children[index].as_ref() {
                        let mut new_word = word_so_far.clone();
                        new_word.push(*letter);
                        let mut new_pos = pos.clone();
                        new_pos.1 += 1;

                        let mut new_notation_word = notation_word.clone();
                        new_notation_word.push(*letter);

                        next_node.check_word_valid(
                            &new_word,
                            start_pos,
                            results,
                            true,
                            board,
                            new_pos,
                            &new_notation_word,
                            joker_positions.clone(),
                        );

                        next_node.add_suffixes(
                            results,
                            board,
                            &self.update_rack(rack.clone(), *letter),
                            new_pos,
                            &new_word,
                            start_pos,
                            true,
                            &new_notation_word,
                            joker_positions.clone(),
                        );
                    }
                }
            }
        }
    }
}
