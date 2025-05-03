/*
 * Mentat - A Scrabble AI
 * Created as a part of Bachelor's thesis at VUT Brno
 * Author: Michal Pavlíček xpavlim00
 * Description: Dictionary is used for switching between different types of data structures.
 */

use std::collections::HashMap;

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
            Dictionary::DAWG(_) => todo!("When finishing DAWG"),
            Dictionary::GADDAG(g) => g.contains(word),
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Dictionary::Trie(t) => t.len(),
            Dictionary::DAWG(_) => 0,
            Dictionary::GADDAG(g) => g.len(),
        }
    }

    pub fn row_plays(
        &self,
        board: &ScrabbleBoard,
        rack: &HashMap<char, usize>,
        row: usize,
    ) -> Vec<(String, (usize, usize), JokerPositions)> {
        match self {
            Dictionary::Trie(_) => todo!("When finishing Trie"),
            Dictionary::DAWG(_) => todo!("When finishing DAWG"),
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
