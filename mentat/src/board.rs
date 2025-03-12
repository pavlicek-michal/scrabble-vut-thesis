use std::collections::HashSet;

use crate::{char_utils, trie::TrieNode};

pub const GRID_SIZE: usize = 15;

type Board<T> = [[Option<T>; GRID_SIZE]; GRID_SIZE];

pub struct ScrabbleBoard<'a> {
    pub grid: Board<char>,
    dict: &'a TrieNode,
    //                row<col<allowed list>
    pub cross_checks: Vec<Vec<Vec<char>>>,
}

pub enum Direction {
    Horizontal,
    Vertical,
}

//                  row  , col
type BoardCoords = (usize, usize);

// In Scrabble, if the first coord is a letter, the play is horizontal
// If the first coord is a number, the play is vertical
pub enum BoardMove {
    HorizontalPlay((char, usize), String),
    VerticalPlay((usize, char), String)
}

impl<'a> ScrabbleBoard<'a> {
    pub fn new(dict: &'a TrieNode) -> Self {
        ScrabbleBoard {
            grid: [[None; GRID_SIZE]; GRID_SIZE],
            dict: dict,
            cross_checks: vec![vec![vec![]; GRID_SIZE]; GRID_SIZE],
        }
    }

    pub fn place_tile(&mut self, (row, col): BoardCoords, tile: char) -> Result<(), String> {
        if row >= GRID_SIZE || col >= GRID_SIZE {
            return Err("Position out of bounds".to_string());
        }
        if self.grid[row][col].is_some() && self.grid[row][col].unwrap() != tile {
            return Err(format!("Square already occupied: {}", self.grid[row][col].unwrap()));
        }
        self.grid[row][col] = Some(tile.to_uppercase().next().unwrap());
        Ok(())
    }

    pub fn place_word(&mut self, (mut row, mut col): BoardCoords, word: &str, direction: Direction) -> Result<(), String> {
        if row >= GRID_SIZE || col >= GRID_SIZE {
            return Err("Position out of bounds".to_string());
        }

        match direction {
            Direction::Horizontal => {
                if col + word.chars().count() > GRID_SIZE {
                    return Err(format!("Word too long for position: {}", word));
                }
            }
            Direction::Vertical => {
                if row + word.chars().count() > GRID_SIZE {
                    return Err(format!("Word too long for position: {}", word));
                }
            }
        }

        for c in word.chars() {
            if self.grid[row][col].is_some() && self.grid[row][col].unwrap() != c {
                return Err(format!("Square [{}, {}] already occupied by tile {}, can't place {} from word {}.", row, col, self.grid[row][col].unwrap(), c, word));
            }
            self.place_tile((row, col), c).unwrap();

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

    fn convert_move_to_coords(&self, play: &BoardMove) -> BoardCoords {
        match play {
            BoardMove::HorizontalPlay((letter, col), _) => {
                if *col >= GRID_SIZE {
                    panic!("Row out of bounds");
                }
                if *letter as usize - 'A' as usize >= GRID_SIZE {
                    panic!("Column out of bounds");
                }
                (*letter as usize - 'A' as usize, *col)
            },
            BoardMove::VerticalPlay((row, letter), _) => {
                if *row >= GRID_SIZE {
                    panic!("Column out of bounds");
                }
                if *letter as usize - 'A' as usize >= GRID_SIZE {
                    panic!("Row out of bounds");
                }
                (*row, *letter as usize - 'A' as usize)
            }
        }
    }

    // function that takes a list of plays from a game and places words onto the board
    // the name of the function specifies this
    pub fn load_moves_from_record(&mut self, moves: Vec<BoardMove>) {
        for play in moves {
            let coords = self.convert_move_to_coords(&play);

            if let BoardMove::HorizontalPlay((_, _), word) = play {
                self.place_word(coords, &word, Direction::Horizontal).unwrap();
            } else if let BoardMove::VerticalPlay((_, _), word) = play {
                self.place_word(coords, &word, Direction::Vertical).unwrap();
            }
        }
    }

    pub fn display(&self) {
        print!("   ");
        for row in 0..GRID_SIZE {
            print!("{}  ", row % 10);
        }

        for row in 0..GRID_SIZE {
            for col in 0..GRID_SIZE {
                if col == 0 {
                    let row_char = (b'A' + row as u8) as char;
                    print!("\n{} ", row_char);
                }
                match self.grid[row][col] {
                    Some(tile) => print!(" {} ", tile),
                    None => print!(" . "),
                }
            }
        }
        println!();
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

        for a in rack.chars() {
            for b in rack.chars() {
                let word = format!("{}{}", a, b);
                if dict.contains(&word) {
                    words.push(word.clone());
                }
            }
        }

        words        
    }

    pub fn is_occupied(&self, coords: BoardCoords) -> bool {
        self.get_tile(coords).is_some()
    }

    pub fn get_tile(&self, (row, col): BoardCoords) -> Option<char> {
        if row >= GRID_SIZE || col >= GRID_SIZE {
            return None;
        }

        self.grid[row][col]
    }

    /// Finds all anchors (tiles adjacent to placed open squares) on the board
    /// TODO: Could be optimized by having a board field "anchors" that is only updated on tile addition
    pub fn get_anchors(&mut self) -> HashSet<BoardCoords> {
        let mut anchors: HashSet<BoardCoords> = HashSet::new();

        for row in 0..GRID_SIZE {
            for col in 0..GRID_SIZE {
                let coords: BoardCoords = (row, col);
                if self.is_occupied(coords) {
                    continue;
                }
                if row > 0 {
                    if self.is_occupied((row-1, col)) {
                        anchors.insert(coords);

                        self.update_cross_checks(coords);
                        continue;
                    }
                }
                if row < GRID_SIZE-1 {
                    if self.is_occupied((row+1, col)) {
                        anchors.insert(coords);

                        self.update_cross_checks(coords);
                        continue;
                    }
                }
                if col > 0 {
                    if self.is_occupied((row, col-1)) {
                        anchors.insert((row, col));
                        continue;
                    }
                }
                if col < GRID_SIZE-1 {
                    if self.is_occupied((row, col+1)) {
                        anchors.insert((row, col));
                        continue;
                    }
                }
            }
        }

        anchors
    }

    fn get_prefix(&self, (row, col): BoardCoords) -> String {
        let mut prefix = String::new();
        let mut index = 1;
        loop {
            if row < index || self.grid[row - index][col].is_none() {
                break;
            }
            prefix.push(self.grid[row - index][col].unwrap());

            index += 1;
        }
        prefix = prefix.chars().rev().collect();
        prefix
    }

    fn get_suffix(&self, (row, col): BoardCoords) -> String {
        let mut suffix = String::new();
        let mut index = 1;
        loop {
            if row + index > GRID_SIZE-1 || self.grid[row + index][col].is_none() {
                break;
            }

            suffix.push(self.grid[row + index][col].unwrap());

            index += 1;
        }
        suffix
    }

    // TODO: Find suitable name (no "find")
    pub fn update_cross_checks(&mut self, tile: BoardCoords) {
        let mut possible_chars: Vec<char> = vec![];

        let prefix = self.get_prefix(tile);
        let suffix = self.get_suffix(tile);

        // for each letter in the Czech alphabet, try if it creates a valid word
        // TODO: Figure out what to do with *
        for chr in char_utils::LETTERS {
            let word = format!("{}{}{}", prefix, chr, suffix);

            if self.dict.contains(&word) {
                possible_chars.push(chr);
            }
        }

        println!("Cross checks for square [{}, {}]: {:?}", tile.0, tile.1, possible_chars);

        self.cross_checks[tile.0][tile.1] = possible_chars;
    }

    pub fn transpose(&self) -> Self {
        let mut new_board = ScrabbleBoard::new(self.dict);

        for row in 0..GRID_SIZE {
            for col in 0..GRID_SIZE {
                new_board.grid[col][row] = self.grid[row][col];
            }
        }

        new_board
    }

    // TODO: function is_occupied(Coords)
}

pub fn demo_scrabble_board(dict: &TrieNode) {
    let mut board = ScrabbleBoard::new(dict);

    board.place_word((4, 1), "HA", Direction::Horizontal).unwrap();
    board.place_word((5, 2), "ATREIDES", Direction::Horizontal).unwrap();
    board.place_word((6, 7), "HOPED", Direction::Horizontal).unwrap();
    board.place_word((5, 9), "SPICE", Direction::Vertical).unwrap();
    board.place_word((7, 7), "KWISATZ", Direction::Horizontal).unwrap();
    board.place_word((9, 8), "MELANGE", Direction::Horizontal).unwrap();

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

    let anchors = board.get_anchors();
    println!("Anchors: {:?}", anchors);

    let game_record: Vec<BoardMove> = vec![
        BoardMove::HorizontalPlay(('E', 0), "DUNE".to_string()),
        BoardMove::VerticalPlay((0, 'A'), "SAND".to_string()),
    ];
    board = ScrabbleBoard::new(dict);
    board.load_moves_from_record(game_record);
    
    board.display();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_prefix() {
        let dict = TrieNode::new();
        let mut board = ScrabbleBoard::new(&dict);
        board.grid[4][1] = Some('H');
        board.grid[5][1] = Some('A');

        assert_eq!(board.get_prefix((5, 1)), "H");

        board.grid[3][1] = Some('D');
        assert_eq!(board.get_prefix((5, 1)), "DH");

        board.grid[2][1] = Some('E');
        assert_eq!(board.get_prefix((5, 1)), "EDH");

        board.grid[1][1] = Some('N');
        assert_eq!(board.get_prefix((5, 1)), "NEDH");

        board.grid[0][1] = Some('U');
        assert_eq!(board.get_prefix((5, 1)), "UNEDH");

        board.grid[6][1] = Some('T');
        assert_eq!(board.get_prefix((5, 1)), "UNEDH");

        assert_eq!(board.get_prefix((0, 0)), "");
        assert_eq!(board.get_prefix((14, 14)), "");
        assert_eq!(board.get_prefix((14, 0)), "");
        assert_eq!(board.get_prefix((0, 14)), "");
    }

    #[test]
    fn test_get_suffix() {
        let dict = TrieNode::new();
        let mut board = ScrabbleBoard::new(&dict);
        board.grid[4][1] = Some('H');
        board.grid[5][1] = Some('A');

        assert_eq!(board.get_suffix((5, 1)), "");

        board.grid[6][1] = Some('T');
        assert_eq!(board.get_suffix((5, 1)), "T");

        board.grid[7][1] = Some('R');
        assert_eq!(board.get_suffix((5, 1)), "TR");

        board.grid[8][1] = Some('E');
        assert_eq!(board.get_suffix((5, 1)), "TRE");

        board.grid[9][1] = Some('I');
        assert_eq!(board.get_suffix((5, 1)), "TREI");

        board.grid[10][1] = Some('D');
        assert_eq!(board.get_suffix((5, 1)), "TREID");

        board.grid[11][1] = Some('E');
        assert_eq!(board.get_suffix((5, 1)), "TREIDE");

        board.grid[12][1] = Some('S');
        assert_eq!(board.get_suffix((5, 1)), "TREIDES");

        board.grid[13][1] = Some('S');
        assert_eq!(board.get_suffix((5, 1)), "TREIDESS");

        assert_eq!(board.get_suffix((14, 14)), "");
        assert_eq!(board.get_suffix((0, 0)), "");
        assert_eq!(board.get_suffix((14, 0)), "");
        assert_eq!(board.get_suffix((0, 14)), "");
    }

    #[test]
    fn test_get_tile() {
        let dict = TrieNode::new();
        let board = ScrabbleBoard::new(&dict);

        assert_eq!(board.get_tile((0, 0)), None);
        assert_eq!(board.get_tile((14, 14)), None);
        assert_eq!(board.get_tile((14, 0)), None);
        assert_eq!(board.get_tile((0, 14)), None);

        let mut board = ScrabbleBoard::new(&dict);
        board.grid[4][1] = Some('H');
        board.grid[5][1] = Some('A');

        assert_eq!(board.get_tile((5, 1)), Some('A'));
        assert_eq!(board.get_tile((4, 1)), Some('H'));
        assert_eq!(board.get_tile((3, 1)), None);
        assert_eq!(board.get_tile((6, 1)), None);
        assert_eq!(board.get_tile((5, 0)), None);
        assert_eq!(board.get_tile((5, 2)), None);
        assert_eq!(board.get_tile((15, 15)), None);

        for row in 0..GRID_SIZE {
            for col in 0..GRID_SIZE {
                board.grid[row][col] = Some('A');
                assert_eq!(board.get_tile((row, col)), Some('A'));
            }
        }
    }

    #[test]
    fn test_is_occupied() {
        let dict = TrieNode::new();
        let board = ScrabbleBoard::new(&dict);

        assert_eq!(board.is_occupied((usize::MAX, usize::MAX)), false);
        assert_eq!(board.is_occupied((0, 0)), false);
        assert_eq!(board.is_occupied((14, 14)), false);
        assert_eq!(board.is_occupied((14, 0)), false);
        assert_eq!(board.is_occupied((0, 14)), false);

        let mut board = ScrabbleBoard::new(&dict);
        board.grid[4][1] = Some('H');
        board.grid[5][1] = Some('A');

        assert_eq!(board.is_occupied((5, 1)), true);
        assert_eq!(board.is_occupied((4, 1)), true);
        assert_eq!(board.is_occupied((3, 1)), false);
        assert_eq!(board.is_occupied((6, 1)), false);
        assert_eq!(board.is_occupied((5, 0)), false);
        assert_eq!(board.is_occupied((5, 2)), false);
        assert_eq!(board.is_occupied((15, 15)), false);

        for row in 0..GRID_SIZE {
            for col in 0..GRID_SIZE {
                board.grid[row][col] = Some('A');
                assert_eq!(board.is_occupied((row, col)), true);
            }
        }
    }

    #[test]
    fn test_move_to_coors() {
        let dict = TrieNode::new();
        let board = ScrabbleBoard::new(&dict);

        let move_ = BoardMove::HorizontalPlay(('E', 0), "DUNE".to_string());
        assert_eq!(board.convert_move_to_coords(&move_), (4, 0));

        let move_ = BoardMove::VerticalPlay((0, 'A'), "SAND".to_string());
        assert_eq!(board.convert_move_to_coords(&move_), (0, 0));

        let move_ = BoardMove::HorizontalPlay(('A', 0), "DUNE".to_string());
        assert_eq!(board.convert_move_to_coords(&move_), (0, 0));

        let move_ = BoardMove::VerticalPlay((0, 'E'), "SAND".to_string());
        assert_eq!(board.convert_move_to_coords(&move_), (0, 4));

        let move_ = BoardMove::HorizontalPlay(('O', 0), "DUNE".to_string());
        assert_eq!(board.convert_move_to_coords(&move_), (14, 0));

        let move_ = BoardMove::VerticalPlay((0, 'O'), "SAND".to_string());
        assert_eq!(board.convert_move_to_coords(&move_), (0, 14));

        let move_ = BoardMove::HorizontalPlay(('G', 0), "DUNE".to_string());
        assert_eq!(board.convert_move_to_coords(&move_), (6, 0));

        let move_ = BoardMove::VerticalPlay((0, 'G'), "SAND".to_string());
        assert_eq!(board.convert_move_to_coords(&move_), (0, 6));

        let move_ = BoardMove::HorizontalPlay(('O', 14), "DUNE".to_string());
        assert_eq!(board.convert_move_to_coords(&move_), (14, 14));

        let move_ = BoardMove::VerticalPlay((14, 'O'), "SAND".to_string());
        assert_eq!(board.convert_move_to_coords(&move_), (14, 14));
    }

    #[test]
    fn test_place_tile() {
        let dict = TrieNode::new();
        let mut board = ScrabbleBoard::new(&dict);

        assert_eq!(board.place_tile((0, 0), 'A'), Ok(()));
        assert_eq!(board.place_tile((14, 14), 'A'), Ok(()));
        assert_eq!(board.place_tile((14, 0), 'A'), Ok(()));
        assert_eq!(board.place_tile((0, 14), 'A'), Ok(()));

        assert_eq!(board.place_tile((0, 0), 'B'), Err("Square already occupied: A".to_string()));
        assert_eq!(board.place_tile((14, 14), 'B'), Err("Square already occupied: A".to_string()));
        assert_eq!(board.place_tile((14, 0), 'B'), Err("Square already occupied: A".to_string()));
        assert_eq!(board.place_tile((0, 14), 'B'), Err("Square already occupied: A".to_string()));

        assert_eq!(board.place_tile((usize::MAX, usize::MAX), 'A'), Err("Position out of bounds".to_string()));
        assert_eq!(board.place_tile((0, usize::MAX), 'A'), Err("Position out of bounds".to_string()));
        assert_eq!(board.place_tile((usize::MAX, 0), 'A'), Err("Position out of bounds".to_string()));
        assert_eq!(board.place_tile((GRID_SIZE, GRID_SIZE), 'A'), Err("Position out of bounds".to_string()));
    }

    #[test]
    fn test_place_word_correct() {
        let dict = TrieNode::new();
        let mut board = ScrabbleBoard::new(&dict);

        assert_eq!(board.place_word((0, 0), "DEAR", Direction::Horizontal), Ok(()));
        assert_eq!(board.place_word((0, 0), "DEAR", Direction::Horizontal), Ok(()));
        assert_eq!(board.place_word((0, 0), "DEAR", Direction::Vertical), Ok(()));
        assert_eq!(board.place_word((0, 4), "DEAR", Direction::Horizontal), Ok(()));
        assert_eq!(board.place_word((4, 0), "DEAR", Direction::Vertical), Ok(()));
        assert_eq!(board.place_word((0, 1), "ENTER", Direction::Vertical), Ok(()));
        assert_eq!(board.place_word((3, 0), "READ", Direction::Horizontal), Ok(()));
        
        // D E A R
        // E . . .
        // A . . .
        // R . . .
        assert_eq!(board.place_word((11, 11), "DEAR", Direction::Horizontal), Ok(()));
        assert_eq!(board.place_word((11, 11), "DEAR", Direction::Vertical), Ok(()));
        
        // D E A R
        // E N D E
        // A D D S
        // R E S T
        assert_eq!(board.place_word((11, 12), "ENDE", Direction::Vertical), Ok(()));
        assert_eq!(board.place_word((11, 13), "ADDS", Direction::Vertical), Ok(()));
        assert_eq!(board.place_word((11, 1), "REST", Direction::Vertical), Ok(()));

        // Czech letters
        board = ScrabbleBoard::new(&dict);
        assert_eq!(board.place_word((0, 0), "ÁČŠŤŘŮÚ", Direction::Horizontal), Ok(()));
        assert_eq!(board.place_word((0, 0), "ÁČŠŤRŮÚ", Direction::Vertical), Ok(()));
        assert_eq!(board.place_word((7, 0), "ÁČŠŤŘŮÚ", Direction::Vertical), Ok(()));
        assert_eq!(board.place_word((0, 7), "ÁČŠŤŘŮÚ", Direction::Horizontal), Ok(()));
    }
    
    #[test]
    fn test_place_word_occupied() {
        let dict = TrieNode::new();
        let mut board = ScrabbleBoard::new(&dict);
    
        assert_eq!(board.place_word((0, 0), "DUNE", Direction::Horizontal), Ok(()));
        assert_eq!(board.place_word((0, 0), "TEST", Direction::Horizontal), Err("Square [0, 0] already occupied by tile D, can't place T from word TEST.".to_string()));
        assert_eq!(board.place_word((0, 1), "TEST", Direction::Vertical), Err("Square [0, 1] already occupied by tile U, can't place T from word TEST.".to_string()));

        assert_eq!(board.place_word((0, 0), "DUNE", Direction::Vertical), Ok(()));
        assert_eq!(board.place_word((0, 0), "TEST", Direction::Vertical), Err("Square [0, 0] already occupied by tile D, can't place T from word TEST.".to_string()));
        assert_eq!(board.place_word((1, 0), "TEST", Direction::Horizontal), Err("Square [1, 0] already occupied by tile U, can't place T from word TEST.".to_string()));
    }

    #[test]
    fn test_place_word_overflow() {
        let dict = TrieNode::new();
        let mut board = ScrabbleBoard::new(&dict);

        // Assuming GRID_SIZE is 15 (common Scrabble board size)
        // Test horizontal overflow
        assert_eq!(board.place_word((0, 14), "DOG", Direction::Horizontal), 
            Err("Word too long for position: DOG".to_string()));
        assert_eq!(board.place_word((0, 12), "HELLO", Direction::Horizontal), 
            Err("Word too long for position: HELLO".to_string()));

        // Test vertical overflow
        assert_eq!(board.place_word((14, 0), "CAT", Direction::Vertical), 
            Err("Word too long for position: CAT".to_string()));
        assert_eq!(board.place_word((12, 0), "HELLO", Direction::Vertical), 
            Err("Word too long for position: HELLO".to_string()));
    }

    #[test]
    fn test_place_word_bounds() {
        let dict = TrieNode::new();
        let mut board = ScrabbleBoard::new(&dict);

        // Test out of bounds starting positions
        assert_eq!(board.place_word((GRID_SIZE, 0), "CAT", Direction::Horizontal), 
            Err("Position out of bounds".to_string()));
        assert_eq!(board.place_word((0, GRID_SIZE), "CAT", Direction::Vertical), 
            Err("Position out of bounds".to_string()));
        assert_eq!(board.place_word((GRID_SIZE, GRID_SIZE), "DOG", Direction::Horizontal), 
            Err("Position out of bounds".to_string()));
    }

    #[test]
    fn test_place_word_edge_cases() {
        let dict = TrieNode::new();
        let mut board = ScrabbleBoard::new(&dict);

        // Test empty word
        assert_eq!(board.place_word((0, 0), "", Direction::Horizontal), Ok(()));
        
        // Test single letter
        assert_eq!(board.place_word((0, 0), "A", Direction::Horizontal), Ok(()));
        assert_eq!(board.place_word((0, 1), "B", Direction::Vertical), Ok(()));

        // Test maximum length word at edge (assuming GRID_SIZE = 15)
        let long_word = "ABCDEFGHIJKLMNO"; // 15 letters
        assert_eq!(board.place_word((0, 0), long_word, Direction::Horizontal), Ok(()));
        assert_eq!(board.place_word((0, 0), long_word, Direction::Vertical), Ok(()));
        
        // Test one position beyond maximum
        let too_long_word = "ABCDEFGHIJKLMNOP"; // 16 letters
        assert_eq!(board.place_word((0, 0), too_long_word, Direction::Horizontal), 
            Err("Word too long for position: ABCDEFGHIJKLMNOP".to_string()));
    }
}