use mentat::{
    board::{self, GRID_SIZE},
    char_utils::LETTERS,
    dictionary::Dictionary,
    notation,
};

#[test]
fn test_anchors_corners() {
    let dict = Dictionary::trie();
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
    let dict = Dictionary::trie();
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
    let dict = Dictionary::trie();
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
    let dict = Dictionary::trie();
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
    let dict = Dictionary::trie();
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
    let dict = Dictionary::trie();
    let mut board = board::ScrabbleBoard::new(&dict);

    board.get_anchors();
    for row in 0..15 {
        for col in 0..15 {
            board.update_cross_checks((row, col));
            assert_eq!(
                board.cross_checks[row][col]
                    .as_ref()
                    .map_or(0, |cc| cc.len()),
                0
            );
        }
    }
}

///! Tests that for a dict with no words but multiple cross check squares, no cross_checks are required
#[test]
fn test_cross_check_empty_dict() {
    let dict = Dictionary::trie();
    let mut board = board::ScrabbleBoard::new(&dict);
    board
        .place_word((5, 2), "ATREIDES", board::Direction::Horizontal)
        .unwrap();
    board
        .place_word((7, 2), "MUADDIBS", board::Direction::Horizontal)
        .unwrap();

    board.get_anchors();
    for row in 0..15 {
        for col in 0..15 {
            if col >= 2 && col <= 9 && (row == 4 || row == 6 || row == 8) {
                assert_eq!(
                    board.cross_checks[row][col]
                        .as_ref()
                        .map_or(0, |cc| cc.len()),
                    0
                );
            } else {
                assert_eq!(board.cross_checks[row][col], None)
            }
        }
    }
}

///! Board has cross check squares, but no words from dictionary are suitable
#[test]
fn test_cross_check_no_suitable_words() {
    let mut dict = Dictionary::trie();
    dict.insert("ATE");
    dict.insert("GNU");
    dict.insert("TIN");
    dict.insert("RAN");
    dict.insert("DAY");
    dict.insert("IDS");

    let mut board = board::ScrabbleBoard::new(&dict);
    board
        .place_word((5, 2), "ATREIDES", board::Direction::Horizontal)
        .unwrap();
    board
        .place_word((7, 2), "MUADDIB", board::Direction::Horizontal)
        .unwrap();

    board.get_anchors();
    for row in 0..15 {
        for col in 0..15 {
            board.update_cross_checks((row, col));

            if col >= 2 && col <= 9 && (row == 4 || row == 6 || row == 8) {
                assert_eq!(
                    board.cross_checks[row][col]
                        .as_ref()
                        .map_or(0, |cc| cc.len()),
                    0
                );
            }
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
    let mut dict = Dictionary::trie();
    dict.insert("NBA");

    let mut board = board::ScrabbleBoard::new(&dict);
    board
        .place_word((1, 1), "AN", board::Direction::Horizontal)
        .unwrap();
    board
        .place_word((2, 1), "AB", board::Direction::Horizontal)
        .unwrap();
    board
        .place_word((3, 1), "A", board::Direction::Horizontal)
        .unwrap();

    let check_pos = (3, 2);

    board.update_cross_checks(check_pos);
    assert!(board.cross_checks[check_pos.0][check_pos.1]
        .as_ref()
        .unwrap()
        .contains(&'A'));

    board.get_anchors();
    for row in 0..15 {
        for col in 0..15 {
            if row == check_pos.0 && col == check_pos.1 {
                continue;
            }
            if (row == 0 && (col == 1 || col == 2)) || (row == 4 && col == 1) {
                assert_eq!(
                    board.cross_checks[row][col]
                        .as_ref()
                        .map_or(0, |cc| cc.len()),
                    0
                );
            } else {
                assert_eq!(board.cross_checks[row][col], None);
            }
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
    let mut dict = Dictionary::trie();
    dict.insert("RUN");
    dict.insert("BUN");
    dict.insert("FUN");

    let mut board = board::ScrabbleBoard::new(&dict);
    board
        .place_word((1, 1), "A", board::Direction::Horizontal)
        .unwrap();
    board
        .place_word((2, 1), "AU", board::Direction::Horizontal)
        .unwrap();
    board
        .place_word((3, 1), "AN", board::Direction::Horizontal)
        .unwrap();

    let check_pos = (1, 2);

    board.update_cross_checks(check_pos);
    assert!(board.cross_checks[check_pos.0][check_pos.1]
        .as_ref()
        .unwrap()
        .contains(&'R'));
    assert!(board.cross_checks[check_pos.0][check_pos.1]
        .as_ref()
        .unwrap()
        .contains(&'B'));
    assert!(board.cross_checks[check_pos.0][check_pos.1]
        .as_ref()
        .unwrap()
        .contains(&'F'));

    // check that no other letters were found by the cross check
    for letter in LETTERS {
        if letter != 'R' && letter != 'B' && letter != 'F' {
            assert!(!board.cross_checks[check_pos.0][check_pos.1]
                .as_ref()
                .unwrap()
                .contains(&letter));
        }
    }

    board.get_anchors();
    for row in 0..15 {
        for col in 0..15 {
            if row == check_pos.0 && col == check_pos.1 {
                continue;
            }

            if (row == 0 && col == 1) || (row == 4 && col == 1) || (row == 4 && col == 2) {
                assert_eq!(
                    board.cross_checks[row][col]
                        .as_ref()
                        .map_or(0, |cc| cc.len()),
                    0
                );
            } else {
                assert_eq!(board.cross_checks[row][col], None);
            }
        }
    }
}

////! Tests that given a dictionary and a board with played
/// words, the cross checks are correctly calculated
#[test]
fn test_cross_check_simple() {
    let mut dict = Dictionary::trie();
    dict.insert("DATA");
    dict.insert("TIN");
    dict.insert("TAN");
    dict.insert("ZIG");
    dict.insert("ZUG");

    let mut board = board::ScrabbleBoard::new(&dict);
    board
        .place_word((5, 2), "ATREIDES", board::Direction::Horizontal)
        .unwrap();
    board
        .place_word((6, 7), "HOPED", board::Direction::Horizontal)
        .unwrap();
    board
        .place_word((5, 9), "SPICE", board::Direction::Vertical)
        .unwrap();
    board
        .place_word((7, 7), "KWISATZ", board::Direction::Horizontal)
        .unwrap();
    board
        .place_word((9, 8), "MELANGE", board::Direction::Horizontal)
        .unwrap();

    board.get_anchors();

    assert!(board.cross_checks[8][13].as_ref().unwrap().contains(&'I')); // zIg
    assert!(board.cross_checks[8][13].as_ref().unwrap().contains(&'U')); // zUg
    assert!(board.cross_checks[8][12].as_ref().unwrap().contains(&'I')); // tIn
    assert!(board.cross_checks[8][12].as_ref().unwrap().contains(&'A')); // tAn
    assert!(board.cross_checks[8][11].as_ref().unwrap().contains(&'T')); // daTa
}

///! Test a real game for anchors
#[test]
fn test_anchors_real_game() {
    let annotated_game = notation::load_game_from_file("./tests/hasty_walton.gdg");

    let dict = Dictionary::trie();
    let mut board = board::ScrabbleBoard::new(&dict);
    board.load_annotated_game(&annotated_game);
    board.display();

    // I will write down where anchors are, and you generate tests for it
    // Anchors are on: 0G, 0I, 0M, 1D, 1G, 1I, 1K, 1L, 2C, 2E, 2G, 2I, 2J
    //                 2L, 2O, 3C, 3E, 3F, 3G, 4C, 4I, 4J, 4L, 5C, 5E, 5F,
    //                 5G, 5H, 5I, 5K, 5L, 5N, 6C, 6E, 6F, 6J, 6L, 6N, 7C,
    //                 7E, 7F, 7G, 7N, 8B, 8G, 8H, 8L, 8M, 8O, 9C, 9E, 9M,
    //                 9N, 10C, 10E, 10F, 10G, 10H, 10L, 10M, 10O, 11C, 11E,
    //                 11G, 11H, 11I, 11J, 11K, 11M, 12B, 12C, 12E, 12F, 12L,
    //                 12M, 13A, 13I, 14B, 14C, 14D, 14E, 14F, 14J, 14K, 14L, 14M
    let anchors = board.get_anchors();

    let expected_anchors = vec![
        (0, 6),
        (0, 8),
        (0, 12),
        (1, 3),
        (1, 6),
        (1, 8),
        (1, 10),
        (1, 11),
        (2, 2),
        (2, 4),
        (2, 6),
        (2, 8),
        (2, 9),
        (2, 11),
        (2, 14),
        (3, 2),
        (3, 4),
        (3, 5),
        (3, 6),
        (4, 2),
        (4, 8),
        (4, 9),
        (4, 11),
        (5, 2),
        (5, 4),
        (5, 5),
        (5, 6),
        (5, 7),
        (5, 8),
        (5, 9),
        (5, 11),
        (5, 13),
        (6, 2),
        (6, 4),
        (6, 5),
        (6, 9),
        (6, 11),
        (6, 13),
        (7, 2),
        (7, 4),
        (7, 5),
        (7, 6),
        (7, 13),
        (8, 1),
        (8, 6),
        (8, 7),
        (8, 11),
        (8, 12),
        (8, 14),
        (9, 2),
        (9, 4),
        (9, 12),
        (9, 13),
        (10, 2),
        (10, 4),
        (10, 5),
        (10, 6),
        (10, 7),
        (10, 11),
        (10, 12),
        (10, 14),
        (11, 2),
        (11, 4),
        (11, 6),
        (11, 7),
        (11, 8),
        (11, 9),
        (11, 10),
        (11, 12),
        (12, 1),
        (12, 2),
        (12, 4),
        (12, 5),
        (12, 11),
        (12, 12),
        (13, 0),
        (13, 8),
        (14, 1),
        (14, 2),
        (14, 3),
        (14, 4),
        (14, 5),
        (14, 9),
        (14, 10),
        (14, 11),
        (14, 12),
    ];

    for anchor in &expected_anchors {
        assert!(anchors.contains(&anchor));
    }

    for row in 0..GRID_SIZE {
        for col in 0..GRID_SIZE {
            if !expected_anchors.contains(&(row, col)) {
                assert!(!anchors.contains(&(row, col)));
            }
        }
    }
}

#[test]
fn test_cross_checks_real_game() {
    let annotated_game = notation::load_game_from_file("./tests/hasty_walton.gdg");

    let dict = Dictionary::trie();
    let mut board = board::ScrabbleBoard::new(&dict);
    board.load_annotated_game(&annotated_game);
    board.display();

    board.get_anchors();

    println!("Cross checks: {:?}", board.cross_checks);
}
