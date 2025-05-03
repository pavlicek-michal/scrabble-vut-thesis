/*
 * Mentat - A Scrabble AI
 * Created as a part of Bachelor's thesis at VUT Brno
 * Author: Michal Pavlíček xpavlim00
 * Description: Unfinished implementation of DAWG (Directed Acyclic Word Graph).
 */

use crate::char_utils;

#[derive(Debug, Clone)]
pub struct DAWGNode {
    pub children: [Option<Box<DAWGNode>>; char_utils::NUM_LETTERS],
    pub is_word: bool,
}
