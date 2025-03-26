use crate::{char_utils, dictionary::Dictionary};

pub const GRID_SIZE: usize = 15;

type Board = [[Tile; GRID_SIZE]; GRID_SIZE];

//                        row  , col
pub type BoardPosition = (usize, usize);

#[derive(Clone)]
pub struct AllowedChars {
    pub chars: Vec<char>,
}

#[derive(Clone)]
pub enum Tile {
    Anchor(Option<AllowedChars>),
    LetterSquare(char),
    EmptySquare,
}

pub struct ScrabbleBoard<'a> {
    pub grid: Board,
    dict: &'a Dictionary,
}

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

impl<'a> ScrabbleBoard<'a> {
    pub fn new(dict: &'a Dictionary) -> Self {
        let grid: Board = std::array::from_fn(|_| std::array::from_fn(|_| Tile::EmptySquare));

        ScrabbleBoard {
            grid: grid,
            dict: dict,
        }
    }

    pub fn place_tile(&mut self, (row, col): BoardPosition, tile: char) -> Result<(), String> {
        self.grid[row][col] = Tile::LetterSquare(tile);
        Ok(())
    }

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

    // function that takes a list of plays from a game and places words onto the board
    // the name of the function specifies this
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

    pub fn display(&self) {
        print!("   ");
        for row in 0..GRID_SIZE {
            let row_char = (b'A' + row as u8) as char;
            print!("{}  ", row_char);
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

    pub fn is_occupied(&self, coords: BoardPosition) -> bool {
        matches!(self.grid[coords.0][coords.1], Tile::LetterSquare(_))
    }

    pub fn get_tile(&self, (row, col): BoardPosition) -> &Tile {
        if row >= GRID_SIZE || col >= GRID_SIZE {
            return &Tile::EmptySquare;
        }

        &self.grid[row][col]
    }

    /// Finds all anchors (tiles adjacent to placed open squares) on the board
    /// TODO: Could be optimized by having a board field "anchors" that is only updated on tile addition
    pub fn get_anchors(&mut self) {
        for row in 0..GRID_SIZE {
            for col in 0..GRID_SIZE {
                let coords: BoardPosition = (row, col);
                if self.is_occupied(coords) {
                    continue;
                }

                // Check if any adjacent tile is occupied
                if row > 0 && self.is_occupied((row - 1, col))
                    || row < GRID_SIZE - 1 && self.is_occupied((row + 1, col))
                    || col > 0 && self.is_occupied((row, col - 1))
                    || col < GRID_SIZE - 1 && self.is_occupied((row, col + 1))
                {
                    self.grid[row][col] = Tile::Anchor(None);
                    self.update_cross_checks(coords);
                }
            }
        }
    }

    fn get_prefix(&self, (row, col): BoardPosition) -> String {
        let mut prefix = String::new();
        let mut index = 1;

        while row >= index {
            match &self.grid[row - index][col] {
                Tile::LetterSquare(c) => prefix.push(*c),
                _ => break,
            }
            index += 1;
        }

        prefix.chars().rev().collect()
    }

    fn get_suffix(&self, (row, col): BoardPosition) -> String {
        let mut suffix = String::new();
        let mut index = 1;

        while row + index < GRID_SIZE {
            match &self.grid[row + index][col] {
                Tile::LetterSquare(c) => suffix.push(*c),
                _ => break,
            }
            index += 1;
        }

        suffix
    }

    pub fn update_cross_checks(&mut self, tile: BoardPosition) {
        let mut possible_chars: Vec<char> = vec![];

        let prefix = self.get_prefix(tile);
        let suffix = self.get_suffix(tile);

        // Iterate over all valid letters in the Czech alphabet
        for chr in char_utils::LETTERS {
            let word = format!("{}{}{}", prefix, chr, suffix);

            if self.dict.contains(&word) {
                possible_chars.push(chr);
            }
        }

        if !possible_chars.is_empty() {
            println!("Possible chars for {:?}: {:?}", tile, possible_chars);
            self.grid[tile.0][tile.1] = Tile::Anchor(Some(AllowedChars {
                chars: possible_chars,
            }));
        }
    }

    pub fn transpose(&self) -> Self {
        let mut new_board = ScrabbleBoard::new(self.dict);

        for row in 0..GRID_SIZE {
            for col in 0..GRID_SIZE {
                new_board.grid[col][row] = self.grid[row][col].clone();
            }
        }

        new_board
    }
}

pub fn demo_scrabble_board(dict: &Dictionary) {
    let mut board = ScrabbleBoard::new(dict);

    board
        .place_word((4, 1), "HA", Direction::Horizontal)
        .unwrap();
    board
        .place_word((5, 2), "ATREIDES", Direction::Horizontal)
        .unwrap();
    board
        .place_word((6, 7), "HOPED", Direction::Horizontal)
        .unwrap();
    board
        .place_word((5, 9), "SPICE", Direction::Vertical)
        .unwrap();
    board
        .place_word((7, 7), "KWISATZ", Direction::Horizontal)
        .unwrap();
    board
        .place_word((9, 8), "MELANGE", Direction::Horizontal)
        .unwrap();

    println!("Scrabble Board:");
    board.display();

    match board.place_tile((7, 7), 'A') {
        Ok(()) => println!("Tile placed successfully"),
        Err(e) => println!("Error: {}", e),
    }

    let anchors = board.get_anchors();
    println!("Anchors: {:?}", anchors);

    let game_record: Vec<WordPlacement> = vec![
        WordPlacement::HorizontalPlacement((0, 'E'), "DUNE".to_string()),
        WordPlacement::VerticalPlacement(('A', 0), "SAND".to_string()),
    ];
    board = ScrabbleBoard::new(dict);
    board.load_moves_from_record(game_record);

    board.display();
}
