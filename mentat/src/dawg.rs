/*
 * Mentat - A Scrabble AI
 * Created as a part of Bachelor's thesis at VUT Brno
 * Author: Michal Pavlíček xpavlim00
 * Description: Unfinished implementation of DAWG (Directed Acyclic Word Graph).
 */

use crate::char_utils;

/**
 * DAWG (Directed Acyclic Word Graph) was supposed to be a minimized trie.
 * There was no time to finish it, so it is not used in the project.
 */
#[derive(Debug, Clone)]
pub struct DAWGNode {
    pub children: [Option<Box<DAWGNode>>; char_utils::NUM_LETTERS],
    pub is_word: bool,
}
