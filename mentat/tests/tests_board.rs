use mentat::board;

#[test]
fn test_anchors_corners() {
    let mut board = board::ScrabbleBoard::new();
    board.place_tile((0, 0), 'A').unwrap();

    let anchors = board.find_anchors();
    assert_eq!(anchors.len(), 2);
    assert!(anchors.contains(&(0, 1)));
    assert!(anchors.contains(&(1, 0)));

    board.place_tile((0, 14), 'A').unwrap();
    let anchors = board.find_anchors();
    assert_eq!(anchors.len(), 4);
    assert!(anchors.contains(&(0, 13)));
    assert!(anchors.contains(&(1, 14)));

    board.place_tile((14, 0), 'A').unwrap();
    let anchors = board.find_anchors();
    assert_eq!(anchors.len(), 6);
    assert!(anchors.contains(&(13, 0)));
    assert!(anchors.contains(&(14, 1)));

    board.place_tile((14, 14), 'A').unwrap();
    let anchors = board.find_anchors();
    assert_eq!(anchors.len(), 8);
    assert!(anchors.contains(&(13, 14)));
    assert!(anchors.contains(&(14, 13)));
}

#[test]
fn test_anchors_corners_longer() {
    let mut board = board::ScrabbleBoard::new();

    board.place_tile((0, 0), 'A').unwrap();
    board.place_tile((0, 1), 'B').unwrap();
    board.place_tile((0, 2), 'C').unwrap();

    let anchors = board.find_anchors();
    assert_eq!(anchors.len(), 4);
    assert!(anchors.contains(&(0, 3)));
    assert!(anchors.contains(&(1, 0)));
    assert!(anchors.contains(&(1, 2)));
    assert!(anchors.contains(&(1, 1)));

    let mut board = board::ScrabbleBoard::new();
    board.place_tile((14, 14), 'A').unwrap();
    board.place_tile((14, 13), 'B').unwrap();
    board.place_tile((13, 14), 'C').unwrap();
    assert_eq!(board.find_anchors().len(), 3);
    assert!(board.find_anchors().contains(&(13, 13)));
    assert!(board.find_anchors().contains(&(12, 14)));
    assert!(board.find_anchors().contains(&(14, 12)));
}

#[test]
fn test_anchors_sides() {
    let mut board = board::ScrabbleBoard::new();
    
    board.place_tile((0, 2), 'C').unwrap();
    board.place_tile((0, 3), 'D').unwrap();
    board.place_tile((0, 4), 'E').unwrap();
    board.place_tile((0, 5), 'B').unwrap();
    board.place_tile((0, 6), 'A').unwrap();

    let anchors = board.find_anchors();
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
    let mut board = board::ScrabbleBoard::new();
    
    board.place_tile((2, 2), 'C').unwrap();
    board.place_tile((2, 3), 'D').unwrap();
    board.place_tile((3, 2), 'E').unwrap();
    board.place_tile((3, 3), 'B').unwrap();
    board.place_tile((2, 4), 'A').unwrap();

    let anchors = board.find_anchors();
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