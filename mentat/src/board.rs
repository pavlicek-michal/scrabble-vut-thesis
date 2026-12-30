/*
 * Mentat - A Scrabble AI
 * Created as a part of Bachelor's thesis at VUT Brno
 * Author: Michal Pavlíček xpavlim00
 * Description: This file contains the board struct and its methods.
 */

use crate::{char_utils, dictionary::Dictionary, gaddag::JokerPositions, notation::AnnotatedGame};
use serde::Serialize;

// how many tiles per row and column
pub const GRID_SIZE: usize = 15;

// board type 2D array of tiles
type Board = [[Tile; GRID_SIZE]; GRID_SIZE];

// multiplier board struct: 2D array of multiplier tiles
#[derive(Clone, Debug)]
pub struct MultiplierBoard {
    pub grid: [[MultiplierTile; GRID_SIZE]; GRID_SIZE],
}

// multiplier tile enum
#[derive(Clone, Debug)]
pub enum MultiplierTile {
    DoubleWord,
    TripleWord,
    DoubleLetter,
    TripleLetter,
    EmptySquare,
}

// Create multiplier board
pub fn create_multiplier_board() -> MultiplierBoard {
    let mut board = MultiplierBoard {
        grid: std::array::from_fn(|_| std::array::from_fn(|_| MultiplierTile::EmptySquare)),
    };

    // Set double word score tiles
    board.grid[1][1] = MultiplierTile::DoubleWord;
    board.grid[2][2] = MultiplierTile::DoubleWord;
    board.grid[3][3] = MultiplierTile::DoubleWord;
    board.grid[4][4] = MultiplierTile::DoubleWord;
    board.grid[1][13] = MultiplierTile::DoubleWord;
    board.grid[2][12] = MultiplierTile::DoubleWord;
    board.grid[3][11] = MultiplierTile::DoubleWord;
    board.grid[4][10] = MultiplierTile::DoubleWord;
    board.grid[13][1] = MultiplierTile::DoubleWord;
    board.grid[12][2] = MultiplierTile::DoubleWord;
    board.grid[11][3] = MultiplierTile::DoubleWord;
    board.grid[10][4] = MultiplierTile::DoubleWord;
    board.grid[13][13] = MultiplierTile::DoubleWord;
    board.grid[12][12] = MultiplierTile::DoubleWord;
    board.grid[11][11] = MultiplierTile::DoubleWord;
    board.grid[10][10] = MultiplierTile::DoubleWord;
    board.grid[7][7] = MultiplierTile::DoubleWord;

    // Set triple word score tiles
    board.grid[0][0] = MultiplierTile::TripleWord;
    board.grid[7][0] = MultiplierTile::TripleWord;
    board.grid[14][0] = MultiplierTile::TripleWord;
    board.grid[0][7] = MultiplierTile::TripleWord;
    board.grid[0][14] = MultiplierTile::TripleWord;
    board.grid[7][14] = MultiplierTile::TripleWord;
    board.grid[14][7] = MultiplierTile::TripleWord;
    board.grid[14][14] = MultiplierTile::TripleWord;

    // Set double letter score tiles
    board.grid[0][3] = MultiplierTile::DoubleLetter;
    board.grid[0][11] = MultiplierTile::DoubleLetter;
    board.grid[2][6] = MultiplierTile::DoubleLetter;
    board.grid[2][8] = MultiplierTile::DoubleLetter;
    board.grid[3][7] = MultiplierTile::DoubleLetter;

    board.grid[3][0] = MultiplierTile::DoubleLetter;
    board.grid[11][0] = MultiplierTile::DoubleLetter;
    board.grid[6][2] = MultiplierTile::DoubleLetter;
    board.grid[8][2] = MultiplierTile::DoubleLetter;
    board.grid[7][3] = MultiplierTile::DoubleLetter;

    board.grid[3][14] = MultiplierTile::DoubleLetter;
    board.grid[11][14] = MultiplierTile::DoubleLetter;
    board.grid[6][12] = MultiplierTile::DoubleLetter;
    board.grid[8][12] = MultiplierTile::DoubleLetter;
    board.grid[7][11] = MultiplierTile::DoubleLetter;

    board.grid[14][3] = MultiplierTile::DoubleLetter;
    board.grid[14][11] = MultiplierTile::DoubleLetter;
    board.grid[12][6] = MultiplierTile::DoubleLetter;
    board.grid[12][8] = MultiplierTile::DoubleLetter;
    board.grid[11][7] = MultiplierTile::DoubleLetter;

    board.grid[6][6] = MultiplierTile::DoubleLetter;
    board.grid[6][8] = MultiplierTile::DoubleLetter;
    board.grid[8][6] = MultiplierTile::DoubleLetter;
    board.grid[8][8] = MultiplierTile::DoubleLetter;

    // Set triple letter score tiles
    board.grid[1][5] = MultiplierTile::TripleLetter;
    board.grid[1][9] = MultiplierTile::TripleLetter;
    board.grid[5][1] = MultiplierTile::TripleLetter;
    board.grid[9][1] = MultiplierTile::TripleLetter;
    board.grid[5][13] = MultiplierTile::TripleLetter;
    board.grid[9][13] = MultiplierTile::TripleLetter;
    board.grid[13][5] = MultiplierTile::TripleLetter;
    board.grid[13][9] = MultiplierTile::TripleLetter;

    board.grid[5][5] = MultiplierTile::TripleLetter;
    board.grid[5][9] = MultiplierTile::TripleLetter;
    board.grid[9][5] = MultiplierTile::TripleLetter;
    board.grid[9][9] = MultiplierTile::TripleLetter;

    board
}

//                        row  , col
pub type BoardPosition = (usize, usize);

// struct to represent allowed characters for a tile
#[derive(Clone, Debug)]
pub struct AllowedChars {
    pub chars: Vec<char>,
}

// tile enum that can be a letter, empty square or anchor
#[derive(Clone, Debug)]
pub enum Tile {
    Anchor(Option<AllowedChars>), // if Some(chars), then cross check was done and these chars are allowed
    LetterSquare(char),
    EmptySquare,
}

// struct to represent the scrabble board
// it contains the grid, dictionary and multiplier board
#[derive(Clone, Debug)]
pub struct ScrabbleBoard<'a> {
    pub grid: Board,
    dict: &'a Dictionary,
    multiplier_board: &'a MultiplierBoard,
}

// direction enum for horizontal or vertical placement
#[derive(Serialize, Clone, Debug, Copy, PartialEq)]
pub enum Direction {
    Horizontal,
    Vertical,
}

// In Scrabble, if the first coord is a letter, the play is vertical
// If the first coord is a number, the play is horizontal
#[derive(Debug)]
pub enum WordPlacement {
    HorizontalPlacement((usize, char), String),
    VerticalPlacement((char, usize), String),
}

// impl for the ScrabbleBoard struct
impl<'a> ScrabbleBoard<'a> {
    pub fn new(dict: &'a Dictionary, multiplier_board: &'a MultiplierBoard) -> Self {
        let grid: Board = std::array::from_fn(|_| std::array::from_fn(|_| Tile::EmptySquare));

        ScrabbleBoard {
            grid: grid,
            dict: dict,
            multiplier_board,
        }
    }

    /**
     * places the char on the board at the given coords
     * @param coords: the coords to place the tile at
     * @param tile: the tile to place
     * @return: Ok(()) if successful, Err(String) if not
     */
    pub fn place_tile(&mut self, (row, col): BoardPosition, tile: char) -> Result<(), String> {
        self.grid[row][col] = Tile::LetterSquare(tile);
        Ok(())
    }

    /**
     * places an empty anchor on the board at the given coords
     * @param coords: the coords to place the tile at
     * @return: Ok(()) if successful, Err(String) if not
     */
    pub fn place_anchor(&mut self, (row, col): BoardPosition) -> Result<(), String> {
        self.grid[row][col] = Tile::Anchor(None);
        Ok(())
    }

    /**
     * places a word on the board at the given coords.
     * uses the place_tile function to place each letter
     * @param coords: the coords to place the tile at
     * @param word: the word to place
     * @param direction: the direction to place the word in
     * @return: Ok(()) if successful, Err(String) if not
     */
    pub fn place_word(
        &mut self,
        (mut row, mut col): BoardPosition,
        word: &str,
        direction: Direction,
    ) -> Result<(), String> {
        for c in word.chars() {
            // . means there is something on the board at these coords, so skip
            if !(c == '.') {
                self.place_tile((row, col), c).unwrap();
            }

            match direction {
                Direction::Horizontal => {
                    col += 1;
                }
                Direction::Vertical => {
                    row += 1;
                }
            }
        }

        Ok(())
    }

    /**
     * converts a move to coords for loading a noted game
     * @param play: the play to convert
     * @return: the coords of the play
     */
    fn convert_move_to_coords(&self, play: &WordPlacement) -> BoardPosition {
        match play {
            WordPlacement::HorizontalPlacement((row, letter), _) => {
                if *row >= GRID_SIZE {
                    panic!("Column out of bounds");
                }
                if *letter as usize - 'A' as usize >= GRID_SIZE {
                    panic!("Row out of bounds");
                }
                (*row, *letter as usize - 'A' as usize)
            }
            WordPlacement::VerticalPlacement((letter, row), _) => {
                if *row >= GRID_SIZE {
                    panic!("Row out of bounds");
                }
                if *letter as usize - 'A' as usize >= GRID_SIZE {
                    panic!("Column out of bounds");
                }
                (*row, *letter as usize - 'A' as usize)
            }
        }
    }

    /**
     * converts a move to coords for loading a noted game
     * @param play: the play to convert
     * @return: the coords of the play
     */
    pub fn load_moves_from_record(&mut self, moves: Vec<WordPlacement>) {
        for play in moves {
            let coords = self.convert_move_to_coords(&play);

            if let WordPlacement::HorizontalPlacement((_, _), word) = play {
                self.place_word(coords, &word, Direction::Horizontal)
                    .unwrap();
            } else if let WordPlacement::VerticalPlacement((_, _), word) = play {
                self.place_word(coords, &word, Direction::Vertical).unwrap();
            }
        }
    }

    /**
     * prints the board to the console
     */
    pub fn display(&self) {
        print!("   ");
        for row in 0..GRID_SIZE {
            let row_char = row;
            print!("{}  ", row_char % 10);
        }

        for row in 0..GRID_SIZE {
            for col in 0..GRID_SIZE {
                if col == 0 {
                    print!("\n{} ", row % 10);
                }
                match self.grid[row][col] {
                    Tile::LetterSquare(tile) => print!(" {} ", tile),
                    Tile::Anchor(_) => {
                        print!(" / ");
                    }
                    Tile::EmptySquare => print!(" . "),
                }
            }
        }
        println!();
    }

    /**
     * checks if the given coords are occupied
     * @param coords: the coords to check
     * @return: true if occupied, false if not
     */
    pub fn is_occupied(&self, coords: BoardPosition) -> bool {
        matches!(self.grid[coords.0][coords.1], Tile::LetterSquare(_))
    }

    /**
     * checks if the given coords are occupied by a letter
     * @param coords: the coords to check
     * @return: true if occupied, false if not
     */
    pub fn get_tile(&self, (row, col): BoardPosition) -> &Tile {
        if row >= GRID_SIZE || col >= GRID_SIZE {
            return &Tile::EmptySquare;
        }

        &self.grid[row][col]
    }

    /**
     * Finds all anchors (tiles adjacent to placed open squares) on the board
     * and does cross checks for the ones that need it.
     * * @return: a vector of all anchors on the board
     */
    pub fn get_anchors(&mut self) {
        let mut is_board_empty = true;

        // for each tile on the board
        for row in 0..GRID_SIZE {
            for col in 0..GRID_SIZE {
                let coords: BoardPosition = (row, col);
                // occupied tile, skip
                if self.is_occupied(coords) {
                    is_board_empty = false;
                    continue;
                }

                // Check if any adjacent tile is occupied
                if row > 0 && self.is_occupied((row - 1, col))
                    || row < GRID_SIZE - 1 && self.is_occupied((row + 1, col))
                {
                    is_board_empty = false;
                    // above or below occupied, so this is an anchor with cross check required
                    self.update_cross_checks(coords);
                } else if col > 0 && self.is_occupied((row, col - 1))
                    || col < GRID_SIZE - 1 && self.is_occupied((row, col + 1))
                {
                    is_board_empty = false;
                    // left or right occupied, so this is an anchor without cross check
                    self.grid[row][col] = Tile::Anchor(None);
                }
            }
        }
        // if nothing was found on the board, then
        // this is the first move and we need to place the anchor in the middle
        if is_board_empty {
            self.grid[7][7] = Tile::Anchor(None);
        }
    }

    /**
     * gets the prefix of a word from the given coords
     * @param coords: the coords to get the prefix from
     * @return: the prefix of the word
     */
    fn get_prefix(&self, (row, col): BoardPosition) -> String {
        let mut prefix = String::new();
        let mut index = 1;

        // while possible look up to find prefix
        while row >= index {
            match &self.grid[row - index][col] {
                Tile::LetterSquare(c) => prefix.push(*c),
                _ => break,
            }
            index += 1;
        }

        prefix.chars().rev().collect()
    }

    /**
     * gets the suffix of a word from the given coords
     * @param coords: the coords to get the suffix from
     * @return: the suffix of the word
     */
    fn get_suffix(&self, (row, col): BoardPosition) -> String {
        let mut suffix = String::new();
        let mut index = 1;

        // while possible look down to find suffix
        while row + index < GRID_SIZE {
            match &self.grid[row + index][col] {
                Tile::LetterSquare(c) => suffix.push(*c),
                _ => break,
            }
            index += 1;
        }

        suffix
    }

    /**
     * updates the cross checks for the given tile by
     * finding all possible letters that can be placed
     * (letters that create a valid word with the prefix and suffix)
     * @param tile: the tile to update cross checks for
     */
    pub fn update_cross_checks(&mut self, tile: BoardPosition) {
        let mut possible_chars: Vec<char> = vec![];

        let prefix = self.get_prefix(tile);
        let suffix = self.get_suffix(tile);

        // Iterate over all valid letters in the Czech alphabet
        for chr in char_utils::LETTERS {
            if chr == '*' {
                continue;
            }

            let word = format!("{}{}{}", prefix, chr, suffix);

            if self.dict.contains(&word) {
                possible_chars.push(chr);
            }
        }

        self.grid[tile.0][tile.1] = Tile::Anchor(Some(AllowedChars {
            chars: possible_chars,
        }));
    }

    /**
     * transposes the board (flips it over the diagonal)
     * @return: the transposed board
     */
    pub fn transpose(&self) -> ScrabbleBoard<'a> {
        let mut new_board = ScrabbleBoard::new(self.dict, self.multiplier_board);

        for row in 0..GRID_SIZE {
            for col in 0..GRID_SIZE {
                match self.grid[row][col] {
                    Tile::LetterSquare(c) => new_board.grid[col][row] = Tile::LetterSquare(c),
                    Tile::EmptySquare => new_board.grid[col][row] = Tile::EmptySquare,
                    Tile::Anchor(_) => new_board.grid[col][row] = Tile::EmptySquare,
                }
            }
        }

        new_board
    }

    /**
     * loads a game from the given annotated game
     * @param annotated_game: the game to load
     */
    pub fn load_annotated_game(&mut self, annotated_game: &AnnotatedGame) {
        for play in annotated_game.get_moves() {
            if let Some(WordPlacement::HorizontalPlacement((_, _), word)) = &play.board_move {
                let coords = self.convert_move_to_coords(&play.board_move.as_ref().unwrap());
                self.place_word(coords, word, Direction::Horizontal)
                    .unwrap();
            } else if let Some(WordPlacement::VerticalPlacement((_, _), word)) = &play.board_move {
                let coords = self.convert_move_to_coords(&play.board_move.as_ref().unwrap());
                self.place_word(coords, word, Direction::Vertical).unwrap();
            }
        }
    }

    /**
     * Function to calculate the score of a word placed on the board
     * @param position: the position to place the word at
     * @param word: the word to place
     * @param direction: the direction to place the word in
     * @param joker_positions: the positions of jokers on the board
     * @param find_perpendicular: if true, find perpendicular words
     * @return: the score of the word and if it is a bingo (7 letters)
     */
    pub fn calculate_score(
        &self,
        position: &BoardPosition,
        word: &str,
        direction: Direction,
        joker_positions: &JokerPositions,
        find_perpendicular: bool,
    ) -> (usize, bool) {
        // the final score
        let mut score = 0;
        let mut row = position.0;
        let mut col = position.1;

        // the multiplier for the word (double/triple word score)
        let mut word_multiplier = 1;

        // if the word is the main word, perpendicular words must be accounted for
        // this is their total score
        let mut perpendicular_score = 0;

        // for each char of word
        for c in word.chars() {
            // joker is worth 0 points
            if !joker_positions.contains(&(row, col)) {
                let mut zero_score = false;
                if row < GRID_SIZE && col < GRID_SIZE {
                    // check if the tile is a joker
                    if let Tile::LetterSquare(letter) = self.grid[row][col] {
                        if letter.is_lowercase() {
                            zero_score = true;
                        }
                    }
                }

                if !zero_score {
                    // if not a joker, add the score of the letter
                    score += char_utils::LETTER_VALUES
                        .iter()
                        .find(|(ch, _)| *ch == c.to_uppercase().next().unwrap())
                        .map_or(0, |(_, value)| *value as usize);
                }
            }

            // user added this letter
            // lowercase were already on board
            // uppercase means perpendicular word can be formed
            if c.is_uppercase() {
                let mut temp_row = row;

                // check multiplier board
                match self.multiplier_board.grid[temp_row][col] {
                    MultiplierTile::DoubleWord => {
                        word_multiplier *= 2;
                    }
                    MultiplierTile::TripleWord => {
                        word_multiplier *= 3;
                    }
                    MultiplierTile::DoubleLetter => {
                        if !joker_positions.contains(&(temp_row, col)) {
                            let mut zero_score = false;
                            if let Tile::LetterSquare(letter) = self.grid[row][col] {
                                if letter.is_lowercase() {
                                    zero_score = true;
                                }
                            }

                            if !zero_score {
                                score += char_utils::LETTER_VALUES
                                    .iter()
                                    .find(|(ch, _)| *ch == c.to_uppercase().next().unwrap())
                                    .map_or(0, |(_, value)| *value as usize);
                            }
                        }
                    }
                    MultiplierTile::TripleLetter => {
                        if !joker_positions.contains(&(row, col)) {
                            let mut zero_score = false;
                            if let Tile::LetterSquare(letter) = self.grid[row][col] {
                                if letter.is_lowercase() {
                                    zero_score = true;
                                }
                            }

                            if !zero_score {
                                score += char_utils::LETTER_VALUES
                                    .iter()
                                    .find(|(ch, _)| *ch == c.to_uppercase().next().unwrap())
                                    .map_or(0, |(_, value)| *value as usize)
                                    * 2;
                            }
                        }
                    }
                    MultiplierTile::EmptySquare => {}
                }

                // if words is main word, find perpendicular words
                if find_perpendicular {
                    // check perpendicular words
                    let mut perpendicular_word = String::new();

                    // find prefix of perpendicular word
                    while temp_row > 0 && self.is_occupied((temp_row - 1, col)) {
                        let letter = match self.grid[temp_row - 1][col] {
                            Tile::LetterSquare(c) => c,
                            Tile::Anchor(_) => {
                                break;
                            }
                            Tile::EmptySquare => {
                                break;
                            }
                        }
                        .to_lowercase()
                        .next()
                        .unwrap();
                        temp_row -= 1;
                        perpendicular_word.insert(0, letter);
                    }

                    // add the user added letter
                    perpendicular_word.push(c);

                    let start_row = temp_row;
                    let mut temp_row = row;

                    // find suffix of perpendicular word
                    while temp_row < GRID_SIZE - 1 && self.is_occupied((temp_row + 1, col)) {
                        let letter = match self.grid[temp_row + 1][col] {
                            Tile::LetterSquare(c) => c,
                            Tile::Anchor(_) => {
                                break;
                            }
                            Tile::EmptySquare => {
                                break;
                            }
                        }
                        .to_lowercase()
                        .next()
                        .unwrap();
                        temp_row += 1;
                        perpendicular_word.push(letter);
                    }

                    if perpendicular_word.chars().count() > 1 {
                        perpendicular_score += self
                            .calculate_score(
                                &(start_row, col),
                                &perpendicular_word,
                                Direction::Vertical,
                                joker_positions,
                                false,
                            )
                            .0;
                    }
                }
            }

            match direction {
                Direction::Horizontal => {
                    col += 1;
                }
                Direction::Vertical => {
                    row += 1;
                }
            }
        }

        // apply the word multiplier to main word
        score *= word_multiplier;
        // add the perpendicular score to the main word score
        score += perpendicular_score;

        // loop over original word to find out if there is 7 capital letters (bingo +50)
        let mut count_uppercase = 0;
        for c in word.chars() {
            if c.is_uppercase() {
                count_uppercase += 1;
            }
        }

        let mut bingo = false;
        if count_uppercase == 7 {
            score += 50;
            bingo = true;
        }

        (score, bingo)
    }
}
