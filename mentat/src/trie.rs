/*
 * Mentat - A Scrabble AI
 * Created as a part of Bachelor's thesis at VUT Brno
 * Author: Michal Pavlíček xpavlim00
 * Description: Trie data structure implementation
 */

use crate::char_utils;

/* Inspiration: https://dev.to/timclicks/two-trie-implementations-in-rust-ones-super-fast-2f3m */
#[derive(Debug, Clone)]
pub struct TrieNode {
    /*
        Each node has 42 children, one for each letter tile.
        26 of them corresponds to English alphabet (without W and Q),
        and 16 is from the Czech alphabet.
    */
    pub children: [Option<Box<TrieNode>>; char_utils::NUM_LETTERS],
    // is this node a word?
    pub is_word: bool,
}

impl TrieNode {
    pub fn new() -> Self {
        TrieNode {
            children: [
                // A,    B,    C,    D,    E,    F,    G,    H,    I,    J,
                None, None, None, None, None, None, None, None, None, None,
                // K,    L,    M,    N,    O,    P,    R,    S,    T,    U,
                None, None, None, None, None, None, None, None, None, None,
                // V,    X,    Y,    Z,    Á     Č     Ď     É,    Ě,    Í,
                None, None, None, None, None, None, None, None, None, None,
                // Ň,    Ó,    Ř,    Š,    Ť,    Ů,    Ú,    Ý,    Ž,    *
                None, None, None, None, None, None, None, None, None, None, None, None,
            ],
            is_word: false,
        }
    }

    /*
     * Insert a word into the trie.
     * The word is inserted letter by letter, creating new nodes as needed.
     * @param word: The word to insert into the trie.
     * The word is expected to be in uppercase.
     */
    pub fn insert(&mut self, word: &str) {
        let mut curr_node: &mut TrieNode = self;

        for chr in word.chars() {
            let index = char_utils::char_to_index(chr);
            // If curr_node.children[index] is None, create a new TrieNode and assign it to the current node's children.
            if curr_node.children[index].is_none() {
                curr_node.children[index] = Some(Box::new(TrieNode::new()));
            }

            // Move to the child node.
            curr_node = curr_node.children[index].as_mut().unwrap();
        }

        // Mark the last node as a word.
        curr_node.is_word = true;
    }

    /*
     * Check if the trie contains a word.
     * @param word: The word to check for in the trie.
     * @return: true if the word is found, false otherwise.
     */
    pub fn contains(self: &TrieNode, word: &str) -> bool {
        if word.chars().count() == 0 {
            return false;
        }

        let mut word_index: usize = 0;
        let mut curr_node: &TrieNode = self;

        // Iterate through each character in the word.
        while word_index < word.chars().count() {
            let chr: char = word.chars().nth(word_index).unwrap();
            let index: usize = char_utils::char_to_index(chr);

            // If children[index] is None, the word is not in the trie.
            if curr_node.children[index].is_none() {
                return false;
            }

            // Move to the child node.
            curr_node = curr_node.children[index].as_ref().unwrap();

            word_index += 1;
        }

        curr_node.is_word
    }
}
