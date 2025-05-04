/*
 * Mentat - A Scrabble AI
 * Created as a part of Bachelor's thesis at VUT Brno
 * Author: Michal Pavlíček xpavlim00
 * Description: Contains GADDAG implementation and all related functions.
 */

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
        }
    }

    /*
     * Insert a word into the GADDAG trie in all possible variations.
     * The word is inserted in the form of "first_half*second_half".
     * The first half is reversed and the second half is not.
     * @param word: The word to insert.
     */
    pub fn insert(&mut self, word: &str) {
        // Use each character in the word as a separator
        for i in 1..(word.chars().count() + 1) {
            let mut first_half = String::new();
            let mut second_half = String::new();

            // Split the word into two halves
            for (j, chr) in word.chars().enumerate() {
                if j < i {
                    first_half.push(chr);
                } else {
                    second_half.push(chr);
                }
            }

            // Reverse the first half
            let final_word = format!(
                "{}*{}",
                first_half.chars().rev().collect::<String>(),
                second_half
            );

            // Insert the word into the GADDAG trie
            self._insert(&final_word);
        }

        // according to theory, this is not needed, but it is easier to test contains() function
        self._insert(format!("*{}", word).as_str());
    }

    /*
     * Insert a word into the GADDAG trie.
     * The word should contain a star, which is used as a separator.
     * @param word: The word to insert.
     */
    fn _insert(&mut self, word: &str) {
        let mut curr_node: &mut GADDAGNode = self;

        for chr in word.chars() {
            let index = char_utils::char_to_index(chr);

            // Check if the child node exists, if not create it
            if curr_node.children[index].is_none() {
                curr_node.children[index] = Some(Box::new(GADDAGNode::new()));
            }
            curr_node = curr_node.children[index].as_mut().unwrap();
        }

        // Mark the end of the word
        curr_node.is_word = true;
    }

    /**
     * Check if the GADDAG contains a word.
     * @param word: The word to check.
     * @return: True if the word is in the GADDAG, false otherwise.
     */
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

            // Check if the child node exists, if not return false
            if curr_node.children[index].is_none() {
                return false;
            }

            // Move to the child node
            curr_node = curr_node.children[index].as_ref().unwrap();

            word_index += 1;
        }

        curr_node.is_word
    }

    /**
     * Get the letters that are preceding a given position on the board.
     * This function checks if there is a letter on the board to the left of the given position.
     * And if there isn't, it calculates how long the prefix can be.
     * @param board: The board to check.
     * @param pos: The position to check.
     * @return: A tuple containing the prefix or the possible length of the prefix.
     *          If prefix is empty, it means that there is no letter on the board and min and max size are returned.
     *          Otherwise a mandatory prefix is returned and min and max size are 0.
     */
    fn get_prefix_from_board(
        &self,
        board: &ScrabbleBoard,
        pos: BoardPosition,
    ) -> (String, (u8, u8)) {
        // either returns tiles already on board or number of empty squares
        let mut prefix = String::new();
        let mut max_size = 0;
        let mut min_size = 0;

        let row = pos.0;
        let mut col = pos.1;

        // get the tile at the given position
        let mut tile = &board.grid[row][col];

        loop {
            match tile {
                Tile::Anchor(_) => {
                    // we don't need to check further because prefix can't contain an anchor (would've already been covered previously)
                    return (prefix, (min_size, max_size));
                }
                // contains a letter, so we need to add it to the prefix
                Tile::LetterSquare(letter) => {
                    prefix.insert(0, *letter);
                    max_size += 1;
                    min_size = max_size;
                }
                // empty square, so we need to check if it is the first one
                // if it is, we need to set min_size to 0, otherwise we can increase max_size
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

    /**
     * Update the rack by removing a letter from it.
     * If the letter count reaches 0, remove it from the rack.
     * @param rack: The rack to update.
     * @param letter: The letter to remove.
     * @return: The updated rack.
     */
    fn consume_letter_from_rack(
        &self,
        mut rack: HashMap<char, usize>,
        letter: char,
    ) -> HashMap<char, usize> {
        if let Some(count) = rack.get_mut(&letter) {
            *count -= 1;
            if *count == 0 {
                rack.remove(&letter);
            }
        }

        rack
    }

    /**
     * Function to find all possible plays in a given row as described in my thesis.
     * It checks all possible prefixes and suffixes for each anchor in the row.
     * @param rack: The rack to use.
     * @param board: The board to use.
     * @param row: The row to check.
     * @return: A vector of tuples containing the word, the position of the anchor and the joker positions.
     */
    pub fn find_row_word_placements(
        &self,
        rack: &HashMap<char, usize>,
        board: &ScrabbleBoard,
        row: usize,
    ) -> Vec<(String, BoardPosition, JokerPositions)> {
        // function inspired by Udacity "Design of Computer Programs" https://learn.udacity.com/courses/cs212
        let mut plays: Vec<(String, BoardPosition, JokerPositions)> = vec![];

        // for each column
        'outer: for col in 0..GRID_SIZE {
            // check if there is an anchor in the column
            if let Tile::Anchor(_) = &board.grid[row][col] {
                // get either what letters are in front of the anchor or how many empty squares are there
                let (prefix, length_allowed) = if col > 0 {
                    self.get_prefix_from_board(board, (row, col - 1))
                } else {
                    ("".to_string(), (0, 0))
                };

                // if there is a letter in front of the anchor, we need to read it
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
                            // no need to continue since the prefix is not in GADDAG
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
                        // we found a separator node, so we can generate all possible suffixes
                        // and add them to the plays vector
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
                }
                // if there is no prefix, we need to generate all possible prefixes
                else {
                    // all possible prefixes have to be generated
                    // two options:
                    // 1) there is nothing following the anchor
                    // 2) there is a letter after the anchor
                    let curr_node = self;
                    if col > 0 {
                        // generate all possible prefixes
                        // this function also calls add_suffixes for each found valid prefix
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

                    // try with empty prefix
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

    /**
     * Function used for generating all possible prefixes for a given position.
     * It tries every letter from the rack and calls add_suffixes for each found valid prefix.
     * @param board: The board to use.
     * @param rack: The rack to use.
     * @param pos: The position to check.
     * @param prefix_so_far: The prefix so far.
     * @param anchor: The position of the anchor.
     * @param plays: The vector of plays to add to.
     * @param joker_positions: The positions of the jokers used.
     */
    fn handle_possible_prefix_letters(
        &self,
        board: &ScrabbleBoard,
        rack: &mut HashMap<char, usize>,
        pos: BoardPosition,
        prefix_so_far: String,
        anchor: BoardPosition,
        plays: &mut Vec<(String, BoardPosition, JokerPositions)>,
        joker_positions: JokerPositions,
    ) {
        // try all letters from rack
        for letter in rack.keys() {
            // * in rack means it's a joker.
            // therefore try every letter in place of it
            if *letter == '*' {
                // trying every letter
                for c in char_utils::LETTERS {
                    if c == '*' {
                        continue;
                    }

                    let index = char_utils::char_to_index(c);

                    // if it can be read by the GADDAG
                    if let Some(next_node) = self.children[index].as_ref() {
                        // add to prefix so far
                        let mut new_prefix_so_far = prefix_so_far.clone();
                        new_prefix_so_far.insert(0, c);
                        // update the rack by removing the letter
                        let mut new_rack = rack.clone();
                        new_rack = self.consume_letter_from_rack(new_rack, *letter);
                        // add the joker position to the list of joker positions
                        let mut new_joker_positions = joker_positions.clone();
                        new_joker_positions.push(pos);

                        // if the letter is in GADDAG, we can try to add suffixes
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

                        // if the position is not the first one, we can try to generate further prefixes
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
            // here, the letter is not a joker

            let index = char_utils::char_to_index(*letter);

            // if the letter is in GADDAG
            if let Some(next_node) = self.children[index].as_ref() {
                // add letter to prefix so far
                let mut new_prefix_so_far = prefix_so_far.clone();
                new_prefix_so_far.insert(0, *letter);

                // update the rack by removing the letter
                let mut new_rack = rack.clone();
                new_rack = self.consume_letter_from_rack(new_rack, *letter);

                // if the letter is in GADDAG, we can try to add suffixes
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

                // if the position is not the first one, we can try to generate further prefixes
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

    /**
     * A function to generate all possible prefixes for a given position.
     * @param board: The board to use.
     * @param rack: The rack to use.
     * @param pos: The position to check.
     * @param prefix_so_far: The prefix so far.
     * @param anchor: The position of the anchor.
     * @param plays: The vector of plays to add to.
     * @param joker_positions: The positions of the jokers used.
     */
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
            // if we hit anchor, stop because the anchor was already covered
            // and we would be finding the same word multiple times
            Tile::Anchor(_) => {
                return;
            }
            // if there is a letter on the board, we need to stop,
            // as we are only generating new prefixes
            Tile::LetterSquare(_) => {
                return;
            }
            // handle the case when there is an empty square
            Tile::EmptySquare => {
                self.handle_possible_prefix_letters(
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

    /**
     * Validates a constructed word and adds it to the results list if valid.
     * @param word_so_far: The word constructed so far in the current traversal.
     * @param start_pos: The starting position of the word on the board.
     * @param results: Vector to store valid word placements.
     * @param anchored: Boolean indicating whether the word is properly anchored to an existing tile.
     * @param board: The current Scrabble board state.
     * @param pos: The current position being checked (typically one beyond the last letter).
     * @param notation_word: The word in display notation (with lowercase for board letters).
     * @param joker_positions: Positions where joker tiles are used in this word.
     */
    fn record_valid_word_placement(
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
        // if the word has been added a suffix and it is a valid word according to GADDAG
        if anchored && self.is_word {
            // check that there is nothing to the right of the word
            let mut right_empty = true;
            if pos.1 < GRID_SIZE {
                if let Tile::LetterSquare(_) = &board.grid[pos.0][pos.1] {
                    right_empty = false;
                }
            }
            if right_empty {
                // add the word to the results vector
                results.push((
                    notation_word.clone(),
                    (start_pos.0, start_pos.1),
                    joker_positions.clone(),
                ));
            }
        }
    }

    /**
     * Function to add suffixes to a given prefix.
     * It is called recursively to generate all possible suffixes for a given prefix.
     * @param results: The vector to store valid word placements.
     * @param board: The current Scrabble board state.
     * @param rack: The rack to use.
     * @param pos: The position to check.
     * @param word_so_far: The word constructed so far in the current traversal.
     * @param start_pos: The starting position of the word on the board.
     * @param anchored: Boolean indicating whether the word is properly anchored to an existing tile.
     * @param notation_word: The word in display notation (with lowercase for board letters).
     * @param joker_positions: Positions where joker tiles are used in this word.
     */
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
        // do not overflow the board
        if pos.1 >= GRID_SIZE {
            return;
        }

        // Inspired by Udacity "Design of Computer Programs" https://learn.udacity.com/courses/cs212
        let tile = &board.grid[pos.0][pos.1];
        // treat the tile differently be it is Anchor, LetterSquare or EmptySquare
        match tile {
            // if it is an anchor, it means cross check control might have been performed on it
            Tile::Anchor(allowed_chars_opt) => {
                // if it had cross check control done, try every allowed char, which also must be in rack
                if let Some(allowed_chars) = allowed_chars_opt {
                    for letter in allowed_chars.chars.iter() {
                        // if the letter in rack is joker, try every allowed char in place of it
                        if let Some(count) = rack.get(&'*') {
                            if *count > 0 {
                                let index = char_utils::char_to_index(*letter);
                                // if the current allowed char is in GADDAG
                                if let Some(next_node) = self.children[index].as_ref() {
                                    // add the letter to the word so far
                                    let mut new_word = word_so_far.clone();
                                    new_word.push(*letter);

                                    // update the position to the right of the anchor
                                    let mut new_pos = pos.clone();
                                    new_pos.1 += 1;

                                    // note that we used joker on this position
                                    let mut new_joker_positions = joker_positions.clone();
                                    new_joker_positions.push(pos);

                                    // add the letter to the notation word
                                    let mut new_notation_word = notation_word.clone();
                                    new_notation_word.push(*letter);

                                    // check if the word is valid
                                    next_node.record_valid_word_placement(
                                        &new_word,
                                        start_pos,
                                        results,
                                        true,
                                        board,
                                        new_pos,
                                        &new_notation_word,
                                        new_joker_positions.clone(),
                                    );

                                    // try to add additional suffixes
                                    next_node.add_suffixes(
                                        results,
                                        board,
                                        &self.consume_letter_from_rack(rack.clone(), '*'),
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

                        // if the allowed char is in rack, try to use it
                        if let Some(count) = rack.get(letter) {
                            if *count > 0 {
                                let index = char_utils::char_to_index(*letter);
                                // if the current allowed char is in GADDAG
                                if let Some(next_node) = self.children[index].as_ref() {
                                    // add the letter to the word so far
                                    let mut new_word = word_so_far.clone();
                                    new_word.push(*letter);

                                    // update the position to the right of the anchor
                                    let mut new_pos = pos.clone();
                                    new_pos.1 += 1;

                                    // note that we used joker on this position
                                    let mut new_notation_word = notation_word.clone();
                                    new_notation_word.push(*letter);

                                    // check if the word is valid
                                    next_node.record_valid_word_placement(
                                        &new_word,
                                        start_pos,
                                        results,
                                        true,
                                        board,
                                        new_pos,
                                        &new_notation_word,
                                        joker_positions.clone(),
                                    );

                                    // try to add additional suffixes
                                    next_node.add_suffixes(
                                        results,
                                        board,
                                        &self.consume_letter_from_rack(rack.clone(), *letter),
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
                        // if the letter in rack is joker, try every allowed char in place of it
                        if *letter == '*' {
                            for c in char_utils::LETTERS {
                                if c == '*' {
                                    continue;
                                }

                                let index = char_utils::char_to_index(c);
                                // if this currently tried letter is in GADDAG
                                if let Some(next_node) = self.children[index].as_ref() {
                                    // add the letter to the word so far
                                    let mut new_word = word_so_far.clone();
                                    new_word.push(c);

                                    // update the position to the right of the anchor
                                    let mut new_pos = pos.clone();
                                    new_pos.1 += 1;

                                    // note that we used joker on this position
                                    let mut new_joker_positions = joker_positions.clone();
                                    new_joker_positions.push(pos);

                                    // add the letter to the notation word
                                    let mut new_notation_word = notation_word.clone();
                                    new_notation_word.push(c);

                                    // check if the word is valid
                                    next_node.record_valid_word_placement(
                                        &new_word,
                                        start_pos,
                                        results,
                                        true,
                                        board,
                                        new_pos,
                                        &new_notation_word,
                                        new_joker_positions.clone(),
                                    );

                                    // try to add additional suffixes
                                    next_node.add_suffixes(
                                        results,
                                        board,
                                        &self.consume_letter_from_rack(rack.clone(), *letter),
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

                        // letter is not a joker, so we can try to use it
                        let index = char_utils::char_to_index(*letter);
                        // if this currently tried letter is in GADDAG
                        if let Some(next_node) = self.children[index].as_ref() {
                            // add the letter to the word so far
                            let mut new_word = word_so_far.clone();
                            new_word.push(*letter);

                            // update the position to the right of the anchor
                            let mut new_pos = pos.clone();
                            new_pos.1 += 1;

                            // note that we used joker on this position
                            let mut new_notation_word = notation_word.clone();
                            new_notation_word.push(*letter);

                            // check if the word is valid
                            next_node.record_valid_word_placement(
                                &new_word,
                                start_pos,
                                results,
                                true,
                                board,
                                new_pos,
                                &new_notation_word,
                                joker_positions.clone(),
                            );

                            // try to add additional suffixes
                            next_node.add_suffixes(
                                results,
                                board,
                                &self.consume_letter_from_rack(rack.clone(), *letter),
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
            // there is a letter on the board, so we need to read it mandatorily
            Tile::LetterSquare(letter) => {
                // mandatorily try to read it
                let index = char_utils::char_to_index(*letter);
                // if it can't be read by GADDAG, we need to stop
                if let Some(next_node) = self.children[index].as_ref() {
                    let mut new_word = word_so_far.clone();
                    new_word.push(*letter);
                    let mut new_pos = pos.clone();
                    new_pos.1 += 1;

                    let mut new_notation_word = notation_word.clone();
                    new_notation_word.push(letter.to_lowercase().next().unwrap());

                    // check if the word is valid
                    next_node.record_valid_word_placement(
                        &new_word,
                        start_pos,
                        results,
                        true,
                        board,
                        new_pos,
                        &new_notation_word,
                        joker_positions.clone(),
                    );

                    // try to add additional suffixes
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
            // the tile is empty, and not an anchor, so we can try to use it
            Tile::EmptySquare => {
                // try every letter from rack
                for letter in rack.keys() {
                    if *letter == '*' {
                        // there is a joker in the rack, so we need to try every letter in place of it
                        for c in char_utils::LETTERS {
                            if c == '*' {
                                continue;
                            }

                            let index = char_utils::char_to_index(c);
                            // if the currently tried letter is in GADDAG
                            if let Some(next_node) = self.children[index].as_ref() {
                                // add the letter to the word so far
                                let mut new_word = word_so_far.clone();
                                new_word.push(c);

                                // update the position to the right of the anchor
                                let mut new_pos = pos.clone();
                                new_pos.1 += 1;

                                // note that we used joker on this position
                                let mut new_joker_positions = joker_positions.clone();
                                new_joker_positions.push(pos);

                                // add the letter to the notation word
                                let mut new_notation_word = notation_word.clone();
                                new_notation_word.push(c);

                                // check if the word is valid
                                next_node.record_valid_word_placement(
                                    &new_word,
                                    start_pos,
                                    results,
                                    true,
                                    board,
                                    new_pos,
                                    &new_notation_word,
                                    new_joker_positions.clone(),
                                );

                                // try to add additional suffixes
                                next_node.add_suffixes(
                                    results,
                                    board,
                                    &self.consume_letter_from_rack(rack.clone(), *letter),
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

                    // letter is not a joker, so we can try to use it
                    let index = char_utils::char_to_index(*letter);
                    // if the currently tried letter is in GADDAG
                    if let Some(next_node) = self.children[index].as_ref() {
                        // add the letter to the word so far
                        let mut new_word = word_so_far.clone();
                        new_word.push(*letter);

                        // update the position to the right of the anchor
                        let mut new_pos = pos.clone();
                        new_pos.1 += 1;

                        // note that we used joker on this position
                        let mut new_notation_word = notation_word.clone();
                        new_notation_word.push(*letter);

                        // check if the word is valid
                        next_node.record_valid_word_placement(
                            &new_word,
                            start_pos,
                            results,
                            true,
                            board,
                            new_pos,
                            &new_notation_word,
                            joker_positions.clone(),
                        );

                        // try to add additional suffixes
                        next_node.add_suffixes(
                            results,
                            board,
                            &self.consume_letter_from_rack(rack.clone(), *letter),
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
