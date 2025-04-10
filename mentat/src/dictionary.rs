use std::collections::HashMap;

use crate::board::BoardPosition;
use crate::board::ScrabbleBoard;
use crate::dawg::DAWGNode;
use crate::gaddag::GADDAGNode;
use crate::gaddag::JokerPositions;
use crate::trie::TrieNode;

#[derive(Debug, Clone)]
pub enum Dictionary {
    Trie(TrieNode),
    DAWG(DAWGNode),
    GADDAG(GADDAGNode),
}

impl Dictionary {
    pub fn trie() -> Self {
        Dictionary::Trie(TrieNode::new())
    }

    pub fn dawg() -> Self {
        todo!()
    }

    pub fn gaddag() -> Self {
        Dictionary::GADDAG(GADDAGNode::new())
    }

    pub fn insert(&mut self, word: &str) {
        match self {
            Dictionary::Trie(t) => t.insert(word),
            Dictionary::DAWG(_) => {}
            Dictionary::GADDAG(g) => g.insert(word),
        }
    }

    pub fn contains(&self, word: &str) -> bool {
        match self {
            Dictionary::Trie(t) => t.contains(word),
            Dictionary::DAWG(d) => todo!("When finishing DAWG"),
            Dictionary::GADDAG(g) => g.contains(word),
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Dictionary::Trie(t) => t.len(),
            Dictionary::DAWG(d) => 0,
            Dictionary::GADDAG(g) => g.len(),
        }
    }

    pub fn find_plays(
        &self,
        board: &ScrabbleBoard,
        anchor: &BoardPosition,
        rack: &HashMap<char, usize>,
    ) -> Vec<String> {
        match self {
            Dictionary::Trie(t) => todo!("When finishing Trie"),
            Dictionary::DAWG(d) => todo!("When finishing DAWG"),
            Dictionary::GADDAG(g) => todo!("asd"), // g.find_plays(board, anchor, rack),
        }
    }

    pub fn row_plays(
        &self,
        board: &ScrabbleBoard,
        rack: &HashMap<char, usize>,
        row: usize,
    ) -> Vec<(String, (usize, usize), JokerPositions)> {
        match self {
            Dictionary::Trie(t) => todo!("When finishing Trie"),
            Dictionary::DAWG(d) => todo!("When finishing DAWG"),
            Dictionary::GADDAG(g) => g.row_plays(rack, board, row),
        }
    }

    pub fn get_gaddag(&self) -> &GADDAGNode {
        match self {
            Dictionary::GADDAG(g) => g,
            _ => panic!("Not a GADDAG dictionary"),
        }
    }
}
