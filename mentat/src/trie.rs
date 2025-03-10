//! This file contains the implementation of the Trie data structure.
//!     Each node has 39 children, one for each letter tile.
//!     The children are stored as a constant length array, which is faster than using a HashMap.

use crate::char_utils;

/* Inspiration: https://dev.to/timclicks/two-trie-implementations-in-rust-ones-super-fast-2f3m */
#[derive(Debug, Clone)]
pub struct TrieNode {
    /*
        Each node has 39 children, one for each letter tile.
        24 of them corresponds to English alphabet (without W and Q),
        and 15 is from the Czech alphabet.
    */
    pub children: [Option<Box<TrieNode>>; char_utils::NUM_LETTERS],
    pub is_word: bool,
    has_children: bool,
    unused_pointers: usize,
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
                None, None, None, None, None, None, None, None, None, None,
            ],
            is_word: false,
            has_children: false,
            unused_pointers: char_utils::NUM_LETTERS,
        }
    }

    pub fn find_states(&self, states: &mut Vec<TrieNode>, find_final: bool) {
        if self.is_word == find_final {
            states.push(self.clone());
        }

        for child in self.children.iter() {
            if let Some(child) = child {
                child.find_states(states, find_final);
            }
        }
    }

    /* converts trie to DAWG using Hopcroft's algorithm */
    pub fn minimize(&self) -> TrieNode {
        let mut partitions: Vec<Vec<TrieNode>> = vec![];

        /* 1st partition into final and non-final states */
        let mut final_states: Vec<TrieNode> = vec![];
        let mut non_final_states: Vec<TrieNode> = vec![];

        self.find_states(&mut final_states, true);
        self.find_states(&mut non_final_states, false);

        // test: print lengths
        println!("Final states: {}, Non-final states: {}", final_states.len(), non_final_states.len());

        partitions.push(final_states);
        partitions.push(non_final_states);

        /* loop */
        loop {
            for partition in partitions.iter() {
                let mut new_partitions: Vec<Vec<TrieNode>> = vec![];
                let current_state: TrieNode = partition[0].clone();
                let was_partitioned: bool = false;

                if !was_partitioned {
                    let new_vec: Vec<TrieNode> = vec![current_state];
                    new_partitions.push(new_vec);
                }
            }

            break;
        }
                

        /* construct DAWG */
        let new_root = TrieNode::new();

        new_root
    }

    pub fn insert(&mut self, word: &str) {
        let mut curr_node: &mut TrieNode = self;

        for chr in word.chars() {
            let index = char_utils::char_to_index(chr);
            if curr_node.children[index].is_none() {
                curr_node.children[index] = Some(Box::new(TrieNode::new()));
                curr_node.unused_pointers -= 1;
            }
            curr_node.has_children = true;
            curr_node = curr_node.children[index].as_mut().unwrap();
        }

        curr_node.is_word = true;
    }

    pub fn count_childless_nodes(&self) -> usize {
        let mut count: usize = 0;
        for child in self.children.iter() {
            if let Some(child) = child {
                if !child.has_children {
                    count += 1;
                }
                count += child.count_childless_nodes();
            }
        }

        count
    }

    pub fn count_unused_pointers(&self) -> usize {
        let mut count: usize = self.unused_pointers;
        for child in self.children.iter() {
            if let Some(child) = child {
                count += child.count_unused_pointers();
            }
        }

        count
    }

    pub fn count_used_pointers(&self) -> usize {
        let mut count: usize = char_utils::NUM_LETTERS - self.unused_pointers;
        for child in self.children.iter() {
            if let Some(child) = child {
                count += child.count_used_pointers();
            }
        }

        count
    }

    pub fn contains(self: &TrieNode, word: &str) -> bool {
        if word.chars().count() == 0 {
            return false;
        }

        let mut word_index: usize = 0;
        let mut curr_node: &TrieNode = self;

        while word_index < word.chars().count() {
            let chr: char = word.chars().nth(word_index).unwrap();
            let index: usize = char_utils::char_to_index(chr);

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
   
    pub fn print_all_words(self: &TrieNode, word: String, depth: usize) {
        let mut word = word.clone();

        for (index, child) in self.children.iter().enumerate() {
            if let Some(child) = child {
                word.push_str(&char_utils::index_to_char(index).to_string());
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
                let chr = char_utils::index_to_char(index);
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
