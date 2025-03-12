use mentat::{board, char_utils::LETTERS, trie::TrieNode};

#[test]
fn test_anchors_corners() {
    let dict = TrieNode::new();
    let mut board = board::ScrabbleBoard::new(&dict);

    board.place_tile((0, 0), 'A').unwrap();

    let anchors = board.get_anchors();
    assert_eq!(anchors.len(), 2);
    assert!(anchors.contains(&(0, 1)));
    assert!(anchors.contains(&(1, 0)));

    board.place_tile((0, 14), 'A').unwrap();
    let anchors = board.get_anchors();
    assert_eq!(anchors.len(), 4);
    assert!(anchors.contains(&(0, 13)));
    assert!(anchors.contains(&(1, 14)));

    board.place_tile((14, 0), 'A').unwrap();
    let anchors = board.get_anchors();
    assert_eq!(anchors.len(), 6);
    assert!(anchors.contains(&(13, 0)));
    assert!(anchors.contains(&(14, 1)));

    board.place_tile((14, 14), 'A').unwrap();
    let anchors = board.get_anchors();
    assert_eq!(anchors.len(), 8);
    assert!(anchors.contains(&(13, 14)));
    assert!(anchors.contains(&(14, 13)));
}

#[test]
fn test_anchors_corners_longer() {
    let dict = TrieNode::new();
    let mut board = board::ScrabbleBoard::new(&dict);

    board.place_tile((0, 0), 'A').unwrap();
    board.place_tile((0, 1), 'B').unwrap();
    board.place_tile((0, 2), 'C').unwrap();

    let anchors = board.get_anchors();
    assert_eq!(anchors.len(), 4);
    assert!(anchors.contains(&(0, 3)));
    assert!(anchors.contains(&(1, 0)));
    assert!(anchors.contains(&(1, 2)));
    assert!(anchors.contains(&(1, 1)));

    let mut board = board::ScrabbleBoard::new(&dict);
    board.place_tile((14, 14), 'A').unwrap();
    board.place_tile((14, 13), 'B').unwrap();
    board.place_tile((13, 14), 'C').unwrap();
    assert_eq!(board.get_anchors().len(), 3);
    assert!(board.get_anchors().contains(&(13, 13)));
    assert!(board.get_anchors().contains(&(12, 14)));
    assert!(board.get_anchors().contains(&(14, 12)));
}

#[test]
fn test_anchors_sides() {
    let dict = TrieNode::new();
    let mut board = board::ScrabbleBoard::new(&dict);
    
    board.place_tile((0, 2), 'C').unwrap();
    board.place_tile((0, 3), 'D').unwrap();
    board.place_tile((0, 4), 'E').unwrap();
    board.place_tile((0, 5), 'B').unwrap();
    board.place_tile((0, 6), 'A').unwrap();

    let anchors = board.get_anchors();
    assert_eq!(anchors.len(), 7);
    assert!(anchors.contains(&(0, 1)));
    assert!(anchors.contains(&(0, 7)));
    assert!(anchors.contains(&(1, 2)));
    assert!(anchors.contains(&(1, 3)));
    assert!(anchors.contains(&(1, 4)));
    assert!(anchors.contains(&(1, 5)));
    assert!(anchors.contains(&(1, 6)));
}

#[test]
fn test_anchors_middle() {
    let dict = TrieNode::new();
    let mut board = board::ScrabbleBoard::new(&dict);
    
    board.place_tile((2, 2), 'C').unwrap();
    board.place_tile((2, 3), 'D').unwrap();
    board.place_tile((3, 2), 'E').unwrap();
    board.place_tile((3, 3), 'B').unwrap();
    board.place_tile((2, 4), 'A').unwrap();

    let anchors = board.get_anchors();
    assert_eq!(anchors.len(), 9);
    assert!(anchors.contains(&(1, 2)));
    assert!(anchors.contains(&(1, 3)));
    assert!(anchors.contains(&(1, 4)));
    assert!(anchors.contains(&(2, 1)));
    assert!(anchors.contains(&(2, 5)));
    assert!(anchors.contains(&(3, 1)));
    assert!(anchors.contains(&(3, 4)));
    assert!(anchors.contains(&(4, 2)));
    assert!(anchors.contains(&(4, 3)));
}

#[test]
fn test_transpose() {
    let dict = TrieNode::new();
    let mut board = board::ScrabbleBoard::new(&dict);

    board.place_tile((0, 0), 'A').unwrap();
    board.place_tile((0, 1), 'B').unwrap();
    board.place_tile((0, 2), 'C').unwrap();
    board.place_tile((0, 3), 'D').unwrap();
    board.place_tile((0, 4), 'E').unwrap();
    board.place_tile((1, 0), 'F').unwrap();
    board.place_tile((4, 4), 'G').unwrap();
    board.place_tile((5, 5), 'H').unwrap();

    let transposed_board = board.transpose();

    assert_eq!(transposed_board.grid[0][0], Some('A'));
    assert_eq!(transposed_board.grid[1][0], Some('B'));
    assert_eq!(transposed_board.grid[2][0], Some('C'));
    assert_eq!(transposed_board.grid[3][0], Some('D'));
    assert_eq!(transposed_board.grid[4][0], Some('E'));
    assert_eq!(transposed_board.grid[0][1], Some('F'));
    assert_eq!(transposed_board.grid[4][4], Some('G'));
    assert_eq!(transposed_board.grid[5][5], Some('H'));
    assert_eq!(transposed_board.grid[0][5], None);
    assert_eq!(transposed_board.grid[5][0], None);
    assert_eq!(transposed_board.grid[5][4], None);
    assert_eq!(transposed_board.grid[0][2], None);
    assert_eq!(transposed_board.grid[0][3], None);
    assert_eq!(transposed_board.grid[1][1], None);
}

////! Tests that for empty dict and board, no cross checks are required
#[test]
fn test_cross_check_empty() {
    let dict = TrieNode::new();
    let mut board = board::ScrabbleBoard::new(&dict);

    board.get_anchors();
    for row in 0..15 {
        for col in 0..15 {
            board.update_cross_checks((row, col));
            assert_eq!(board.cross_checks[row][col].len(), 0);
        }
    }
}

///! Tests that for a dict with no words but multiple cross check squares, no cross_checks are required
#[test]
fn test_cross_check_empty_dict() {
    let dict = TrieNode::new();
    let mut board = board::ScrabbleBoard::new(&dict);
    board.place_word((5, 2), "ATREIDES", board::Direction::Horizontal).unwrap();
    board.place_word((7, 2), "MUADDIB", board::Direction::Horizontal).unwrap();

    board.get_anchors();
    for row in 0..15 {
        for col in 0..15 {
            board.update_cross_checks((row, col));
            assert_eq!(board.cross_checks[row][col].len(), 0);
        }
    }
}

///! Board has cross check squares, but no words from dictionary are suitable
#[test]
fn test_cross_check_no_suitable_words() {
    let mut dict = TrieNode::new();
    dict.insert("ATE");
    dict.insert("GNU");
    dict.insert("TIN");
    dict.insert("RAN");
    dict.insert("DAY");
    dict.insert("IDS");

    let mut board = board::ScrabbleBoard::new(&dict);
    board.place_word((5, 2), "ATREIDES", board::Direction::Horizontal).unwrap();
    board.place_word((7, 2), "MUADDIB", board::Direction::Horizontal).unwrap();

    board.get_anchors();
    for row in 0..15 {
        for col in 0..15 {
            board.update_cross_checks((row, col));
            assert_eq!(board.cross_checks[row][col].len(), 0);
        }
    }
}

/*
    Ensures that cross checks correctly find suffix in the DOWN direction.
    This test calculates cross checks for [1, 2] with dict RUN, FUN, BUN.
       0  1  2  3 
    0  .  .  .  .
    1  .  A  N  .
    2  .  A  B  .
    3  .  A  ?  .
    4  .  .  .  .
    On the ? square (3, 2), there could only be an "A" if only word in dict is "NBA"
*/
#[test]
fn test_cross_check_above() {
    let mut dict = TrieNode::new();
    dict.insert("NBA");

    let mut board = board::ScrabbleBoard::new(&dict);
    board.place_word((1, 1), "AN", board::Direction::Horizontal).unwrap();
    board.place_word((2, 1), "AB", board::Direction::Horizontal).unwrap();
    board.place_word((3, 1), "A", board::Direction::Horizontal).unwrap();

    let check_pos = (3, 2);

    board.update_cross_checks(check_pos);
    assert!(board.cross_checks[check_pos.0][check_pos.1].contains(&'A'));

    board.get_anchors();
    for row in 0..15 {
        for col in 0..15 {
            if row == check_pos.0 && col == check_pos.1 {
                continue;
            }
            board.update_cross_checks((row, col));
            assert_eq!(board.cross_checks[row][col].len(), 0);
        }
    }
}

/*
    Ensures that cross checks correctly find suffix in the DOWN direction.
    This test calculates cross checks for [1, 2] with dict RUN, FUN, BUN.

       0  1  2  3 
    0  .  .  .  .
    1  .  A  ?  .
    2  .  A  U  .
    3  .  A  N  .
    4  .  .  .  .
 */
#[test]
fn test_cross_check_below() {
    let mut dict = TrieNode::new();
    dict.insert("RUN");
    dict.insert("BUN");
    dict.insert("FUN");

    let mut board = board::ScrabbleBoard::new(&dict);
    board.place_word((1, 1), "A", board::Direction::Horizontal).unwrap();
    board.place_word((2, 1), "AU", board::Direction::Horizontal).unwrap();
    board.place_word((3, 1), "AN", board::Direction::Horizontal).unwrap();

    let check_pos = (1, 2);

    board.update_cross_checks(check_pos);
    assert!(board.cross_checks[check_pos.0][check_pos.1].contains(&'R'));
    assert!(board.cross_checks[check_pos.0][check_pos.1].contains(&'B'));
    assert!(board.cross_checks[check_pos.0][check_pos.1].contains(&'F'));

    // check that no other letters were found by the cross check
    for letter in LETTERS {
        if letter != 'R' && letter != 'B' && letter != 'F' {
            assert!(!board.cross_checks[check_pos.0][check_pos.1].contains(&letter));
        }
    }

    board.get_anchors();
    for row in 0..15 {
        for col in 0..15 {
            if row == check_pos.0 && col == check_pos.1 {
                continue;
            }
            board.update_cross_checks((row, col));
            assert_eq!(board.cross_checks[row][col].len(), 0);
        }
    }
}

////! Tests that given a dictionary and a board with played 
#[test]
fn test_cross_check_simple() {
    let mut dict = TrieNode::new();
    dict.insert("DATA");
    dict.insert("TIN");
    dict.insert("TAN");
    dict.insert("ZIG");
    dict.insert("ZUG");

    let mut board = board::ScrabbleBoard::new(&dict);
    board.place_word((5, 2), "ATREIDES", board::Direction::Horizontal).unwrap();
    board.place_word((6, 7), "HOPED", board::Direction::Horizontal).unwrap();
    board.place_word((5, 9), "SPICE", board::Direction::Vertical).unwrap();
    board.place_word((7, 7), "KWISATZ", board::Direction::Horizontal).unwrap();
    board.place_word((9, 8), "MELANGE", board::Direction::Horizontal).unwrap();

    board.get_anchors();

    assert_eq!(board.cross_checks[8][13].len(), 2);
    assert!(board.cross_checks[8][13].contains(&'I')); // zIg
    assert!(board.cross_checks[8][13].contains(&'U')); // zUg
    assert_eq!(board.cross_checks[8][12].len(), 2);
    assert!(board.cross_checks[8][12].contains(&'I')); // tIn
    assert!(board.cross_checks[8][12].contains(&'A')); // tAn
    assert_eq!(board.cross_checks[8][11].len(), 1);
    assert!(board.cross_checks[8][11].contains(&'T')); // daTa
}

// TODO: Figure out if correct and add multiple more tests