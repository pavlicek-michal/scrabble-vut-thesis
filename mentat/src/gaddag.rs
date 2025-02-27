//! This file contains the implementation of the Trie data structure.
//!     Each node has 39 children, one for each letter tile.
//!     The children are stored as a constant length array, which is faster than using a HashMap.

/* There is 39 distinct letters in Czech version of Scrabble */
pub const NUM_LETTERS: usize = 40;

/* these are the letters */
pub const LETTERS: [char; NUM_LETTERS] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J',
    'K', 'L', 'M', 'N', 'O', 'P', 'R', 'S', 'T', 'U',
    'V', 'X', 'Y', 'Z', 'Á', 'Č', 'Ď', 'É', 'Ě', 'Í',
    'Ň', 'Ó', 'Ř', 'Š', 'Ť', 'Ů', 'Ú', 'Ý', 'Ž', '*' // * is for GADDAG middle of word distinction
];

/* Inspiration: https://dev.to/timclicks/two-trie-implementations-in-rust-ones-super-fast-2f3m */
#[derive(Debug, Clone)]
pub struct GADDAGNode {
    /*
        Each node has 39 children, one for each letter tile.
        24 of them corresponds to English alphabet (without W and Q),
        and 15 is from the Czech alphabet.
    */
    children: [Option<Box<GADDAGNode>>; NUM_LETTERS],
    is_word: bool,
    has_children: bool,
    unused_pointers: usize,
}

impl GADDAGNode {
    pub fn new() -> Self {
        GADDAGNode {
            children: [
                // A,    B,    C,    D,    E,    F,    G,    H,    I,    J,
                None, None, None, None, None, None, None, None, None, None, 
                // K,    L,    M,    N,    O,    P,    R,    S,    T,    U,
                None, None, None, None, None, None, None, None, None, None,
                // V,    X,    Y,    Z,    Á     Č     Ď     É,    Ě,    Í, 
                None, None, None, None, None, None, None, None, None, None, 
                // Ň,    Ó,    Ř,    Š,    Ť,    Ů,    Ú,    Ý,    Ž,    *
                None, None, None, None, None, None, None, None, None, None
            ],
            is_word: false,
            has_children: false,
            unused_pointers: NUM_LETTERS,
        }
    }

    pub fn find_states(&self, states: &mut Vec<GADDAGNode>, find_final: bool) {
        if self.is_word == find_final {
            states.push(self.clone());
        }

        for child in self.children.iter() {
            if let Some(child) = child {
                child.find_states(states, find_final);
            }
        }
    }

    pub fn insert(&mut self, word: &str) {
        // generates all word variations for gaddag
        for i in 1..(word.len()+1) {
            let mut first_half = String::new();
            let mut second_half = String::new();
            for (j, chr) in word.chars().enumerate() {
                if j < i {
                    first_half.push(chr);
                } else {
                    second_half.push(chr);
                }
            }
            
            let final_word = format!("{}*{}", first_half.chars().rev().collect::<String>(), second_half);
            self._insert(&final_word);
        }
    }

    fn _insert(&mut self, word: &str) {
        let mut curr_node: &mut GADDAGNode = self;

        for chr in word.chars() {
            let index = GADDAGNode::char_to_index(chr);
            if curr_node.children[index].is_none() {
                curr_node.children[index] = Some(Box::new(GADDAGNode::new()));
                curr_node.unused_pointers -= 1;
            }
            curr_node.has_children = true;
            curr_node = curr_node.children[index].as_mut().unwrap();
        }

        curr_node.is_word = true;
    }

    pub fn contains(self: &GADDAGNode, word: &str) -> bool {
        if word.chars().count() == 0 {
            return false;
        }

        let mut word_index: usize = 0;
        let mut curr_node: &GADDAGNode = self;

        while word_index < word.chars().count() {
            let chr: char = word.chars().nth(word_index).unwrap();
            let index: usize = GADDAGNode::char_to_index(chr);

            if curr_node.children[index].is_none() {
                return false;
            }

            curr_node = curr_node.children[index].as_ref().unwrap();
            
            word_index += 1;
        }

        curr_node.is_word
    }

    pub fn len(&self) -> usize {
        let mut len: usize = 0;
        for child in self.children.iter() {
            if let Some(child) = child {
                len += child.len();
            }
        }

        len + 1
    }

    fn index_to_char(index: usize) -> char {
        if index < 16 {
            return (index as u8 + 'A' as u8) as char;
        } else if index >= 16 && index < 21 {
            return (index as u8 + 'A' as u8 + 1) as char;
        } else if index >= 21 && index < 24 {
            return (index as u8 + 'A' as u8 + 2) as char;
        } else if index == 24 {
            return 'Á';
        } else if index == 25 {
            return 'Č';
        } else if index == 26 {
            return 'Ď';
        } else if index == 27 {
            return 'É';
        } else if index == 28 {
            return 'Ě';
        } else if index == 29 {
            return 'Í';
        } else if index == 30 {
            return 'Ň';
        } else if index == 31 {
            return 'Ó';
        } else if index == 32 {
            return 'Ř';
        } else if index == 33 {
            return 'Š';
        } else if index == 34 {
            return 'Ť';
        } else if index == 35 {
            return 'Ů';
        } else if index == 36 {
            return 'Ú';
        } else if index == 37 {
            return 'Ý';
        } else if index == 38 {
            return 'Ž';
        } else if index == 39 {
            return '*';
        } else {
            panic!("Invalid index: {}", index);
        }
    }

    fn char_to_index(chr: char) -> usize {
        if chr >= 'A' && chr <= 'P' {
            return chr as usize - 'A' as usize;
        } else if chr >= 'Q' && chr <= 'V' {
            return chr as usize - 'A' as usize - 1;
        } else if chr >= 'W' && chr <= 'Z' {
            return chr as usize - 'A' as usize - 2;
        } else if chr == 'Á' {
            return 24;
        } else if chr == 'Č' {
            return 25;
        } else if chr == 'Ď' {
            return 26;
        } else if chr == 'É' {
            return 27;
        } else if chr == 'Ě' {
            return 28;
        } else if chr == 'Í' {
            return 29;
        } else if chr == 'Ň' {
            return 30;
        } else if chr == 'Ó' {
            return 31;
        } else if chr == 'Ř' {
            return 32;
        } else if chr == 'Š' {
            return 33;
        } else if chr == 'Ť' {
            return 34;
        } else if chr == 'Ů' {
            return 35;
        } else if chr == 'Ú' {
            return 36;
        } else if chr == 'Ý' {
            return 37;
        } else if chr == 'Ž' {
            return 38;
        } else if chr == '*' {
            return 39;
        } else {
            panic!("Invalid character: {}", chr);
        }
    }
    
    pub fn print_all_words(self: &GADDAGNode, word: String, depth: usize) {
        let mut word = word.clone();

        for (index, child) in self.children.iter().enumerate() {
            if let Some(child) = child {
                word.push_str(&GADDAGNode::index_to_char(index).to_string());
                if child.is_word {
                    println!("{}", word);
                }
                child.print_all_words(word.clone(), depth + 1);
                word.pop();
            }
        }
    }

    pub fn print_trie_visual(&self, level: usize) {
        for (index, child) in self.children.iter().enumerate() {
            if let Some(child) = child {
                let chr = GADDAGNode::index_to_char(index);
                let indentation = "  ".repeat(level);
                
                if child.is_word {
                    println!("{}|-- {} (EOW)", indentation, chr);
                } else {
                    println!("{}|-- {}", indentation, chr);
                }
                
                child.print_trie_visual(level + 1);
            }
        }
    }
}
