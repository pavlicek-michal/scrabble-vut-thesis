use crate::char_utils;

#[derive(Debug, Clone)]
pub struct DAWGNode {
    /*
        Each node has 39 children, one for each letter tile.
        24 of them corresponds to English alphabet (without W and Q),
        and 15 is from the Czech alphabet.
    */
    pub children: [Option<Box<DAWGNode>>; char_utils::NUM_LETTERS],
    pub is_word: bool,
    has_children: bool,
    unused_pointers: usize,
}
