use mentat::char_utils;

/// Test that the char_to_index function works as expected
#[test]
fn test_index_to_char() {
    for (index, &letter) in char_utils::LETTERS.iter().enumerate() {
        // Test that index_to_char and char_to_index are consistently the same if reversed
        assert_eq!(
            char_utils::index_to_char(index),
            char_utils::index_to_char(char_utils::char_to_index(letter))
        );
        assert_eq!(
            char_utils::char_to_index(letter),
            char_utils::char_to_index(char_utils::index_to_char(index))
        );

        // Also test the direct mapping for clarity
        assert_eq!(char_utils::char_to_index(letter), index);
        assert_eq!(char_utils::index_to_char(index), letter);
    }
}

/// Test that the char_to_index function works as expected
#[test]
fn test_chr_to_index() {
    assert_eq!(char_utils::char_to_index('A'), 0);
    assert_eq!(char_utils::char_to_index('B'), 1);
    assert_eq!(char_utils::char_to_index('C'), 2);
    assert_eq!(char_utils::char_to_index('D'), 3);
    assert_eq!(char_utils::char_to_index('E'), 4);
    assert_eq!(char_utils::char_to_index('F'), 5);
    assert_eq!(char_utils::char_to_index('G'), 6);
    assert_eq!(char_utils::char_to_index('H'), 7);
    assert_eq!(char_utils::char_to_index('I'), 8);
    assert_eq!(char_utils::char_to_index('J'), 9);
    assert_eq!(char_utils::char_to_index('K'), 10);
    assert_eq!(char_utils::char_to_index('L'), 11);
    assert_eq!(char_utils::char_to_index('M'), 12);
    assert_eq!(char_utils::char_to_index('N'), 13);
    assert_eq!(char_utils::char_to_index('O'), 14);
    assert_eq!(char_utils::char_to_index('P'), 15);
    assert_eq!(char_utils::char_to_index('R'), 16);
    assert_eq!(char_utils::char_to_index('S'), 17);
    assert_eq!(char_utils::char_to_index('T'), 18);
    assert_eq!(char_utils::char_to_index('U'), 19);
    assert_eq!(char_utils::char_to_index('V'), 20);
    assert_eq!(char_utils::char_to_index('X'), 21);
    assert_eq!(char_utils::char_to_index('Y'), 22);
    assert_eq!(char_utils::char_to_index('Z'), 23);
    assert_eq!(char_utils::char_to_index('Á'), 24);
    assert_eq!(char_utils::char_to_index('Č'), 25);
    assert_eq!(char_utils::char_to_index('Ď'), 26);
    assert_eq!(char_utils::char_to_index('É'), 27);
    assert_eq!(char_utils::char_to_index('Ě'), 28);
    assert_eq!(char_utils::char_to_index('Í'), 29);
    assert_eq!(char_utils::char_to_index('Ň'), 30);
    assert_eq!(char_utils::char_to_index('Ó'), 31);
    assert_eq!(char_utils::char_to_index('Ř'), 32);
    assert_eq!(char_utils::char_to_index('Š'), 33);
    assert_eq!(char_utils::char_to_index('Ť'), 34);
    assert_eq!(char_utils::char_to_index('Ů'), 35);
    assert_eq!(char_utils::char_to_index('Ú'), 36);
    assert_eq!(char_utils::char_to_index('Ý'), 37);
    assert_eq!(char_utils::char_to_index('Ž'), 38);
    assert_eq!(char_utils::char_to_index('*'), 39);
}

/// Checks that the entered counts of letters add up to 100 (total number of tiles in Scrabble)
#[test]
fn test_tile_counts() {
    let mut total = 0;
    for &(_, count) in char_utils::LETTER_COUNTS.iter() {
        total += count;
    }
    assert_eq!(total, 100);
}
