//! This file contains the implementation of the Trie data structure.
//!     Each node has 39 children, one for each letter tile.
//!     The children are stored as a constant length array, which is faster than using a HashMap.

use std::collections::HashMap;

/* There is 39 distinct letters in Czech version of Scrabble */
pub const NUM_LETTERS: usize = 39;

/* these are the letters */
pub const LETTERS: [char; NUM_LETTERS] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J',
    'K', 'L', 'M', 'N', 'O', 'P', 'R', 'S', 'T', 'U',
    'V', 'X', 'Y', 'Z', 'Á', 'Č', 'Ď', 'É', 'Ě', 'Í',
    'Ň', 'Ó', 'Ř', 'Š', 'Ť', 'Ů', 'Ú', 'Ý', 'Ž'
];

/* Inspiration: https://dev.to/timclicks/two-trie-implementations-in-rust-ones-super-fast-2f3m */
#[derive(Debug, Clone)]
pub struct TrieNode {
    /*
        Each node has 39 children, one for each letter tile.
        24 of them corresponds to English alphabet (without W and Q),
        and 15 is from the Czech alphabet.
    */
    children: [Option<Box<TrieNode>>; NUM_LETTERS],
    is_word: bool,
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
                // Ň,    Ó,    Ř,    Š,    Ť,    Ů,    Ú,    Ý,    Ž
                None, None, None, None, None, None, None, None, None
            ],
            is_word: false,
            has_children: false,
            unused_pointers: NUM_LETTERS,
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

                for state in partition.iter() {

                }

                if !was_partitioned {
                    let new_vec: Vec<TrieNode> = vec![current_state];
                    new_partitions.push(new_vec);
                }

                cu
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
            let index = TrieNode::char_to_index(chr);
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
        let mut count: usize = NUM_LETTERS - self.unused_pointers;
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
            let index: usize = TrieNode::char_to_index(chr);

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
        } else {
            panic!("Invalid character: {}", chr);
        }
    }
    
    pub fn print_all_words(self: &TrieNode, word: String, depth: usize) {
        let mut word = word.clone();

        for (index, child) in self.children.iter().enumerate() {
            if let Some(child) = child {
                word.push_str(&TrieNode::index_to_char(index).to_string());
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
                let chr = TrieNode::index_to_char(index);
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

/* tests */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trie_node_new() {
        let node = TrieNode::new();
        assert_eq!(node.children.len(), NUM_LETTERS);
        assert_eq!(node.is_word, false);
    }

    #[test]
    fn test_insert_ascii() {
        let mut trie = TrieNode::new();

        trie.insert("PAUL");
        assert_eq!(true, trie.contains("PAUL"));
        
        trie.insert("ATREIDES");
        trie.insert("MELANGE");
        trie.insert("FREMEN");
        trie.insert("SPICE");
        trie.insert("SANDVORM");

        assert_eq!(true, trie.contains("PAUL"));
        assert_eq!(true, trie.contains("ATREIDES"));
        assert_eq!(true, trie.contains("MELANGE"));
        assert_eq!(true, trie.contains("FREMEN"));
        assert_eq!(true, trie.contains("SPICE"));
        assert_eq!(true, trie.contains("SANDVORM"));

        assert_eq!(false, trie.contains("PAULA"));
        assert_eq!(false, trie.contains("ATREIDE"));
        assert_eq!(false, trie.contains("MELANG"));
        assert_eq!(false, trie.contains("FREMENN"));
        assert_eq!(false, trie.contains("SPACE"));
    }

    #[test]
    fn test_insert_unicode() {
        let mut trie = TrieNode::new();

        trie.insert("ÁČĎÉĚÍŇÓŘŠŤŮÚÝŽ");
        assert_eq!(true, trie.contains("ÁČĎÉĚÍŇÓŘŠŤŮÚÝŽ"));

        trie.insert("POUŠŤ");
        trie.insert("KOŘENÍ");
        trie.insert("PROROCTVÍ");
        trie.insert("MELANŽ");
        trie.insert("PÍSEČNÍ");
        trie.insert("ČERVI");

        assert_eq!(true, trie.contains("POUŠŤ"));
        assert_eq!(true, trie.contains("KOŘENÍ"));
        assert_eq!(true, trie.contains("PROROCTVÍ"));
        assert_eq!(true, trie.contains("MELANŽ"));
        assert_eq!(true, trie.contains("PÍSEČNÍ"));
        assert_eq!(true, trie.contains("ČERVI"));

        assert_eq!(false, trie.contains("POUŠŤA"));
        assert_eq!(false, trie.contains("POUŠŠ"));
        assert_eq!(false, trie.contains("POUŠŽ"));
        assert_eq!(false, trie.contains("KOŘEN"));
        assert_eq!(false, trie.contains("PROROCTV"));
        assert_eq!(false, trie.contains("MELANŽA"));
        assert_eq!(false, trie.contains("PÍSEČNÝ"));
        assert_eq!(false, trie.contains("PÍSEČNI"));
        assert_eq!(false, trie.contains("PÍSECNÍ"));
        assert_eq!(false, trie.contains("PISEČNÍ"));
        assert_eq!(false, trie.contains(""));

    }

    #[test]
    fn test_correct_len() {
        let mut trie = TrieNode::new();

        trie.insert("POUŠŤ");
        trie.insert("POUŠTI");
        trie.insert("POUŠTNÍ");
        trie.insert("POUŠTĚ");
        trie.insert("POUŠTÍM");


        // trie should have 13 nodes:
        //      root, P, O, U, Š, Ť, T, I, N, Í, Ě, Í, M
        let mut trie_len: usize = trie.len();
        assert_eq!(trie_len, 13);

        // now, no optimizations are present, so since
        // SOUŠ starts with S, it should insert all new letters
        // => trie length should get increased by 4
        trie.insert("SOUŠ");
        trie_len += 4;
        assert_eq!(trie_len, trie.len());


        // ensure that adding "ČERV" then "ČERVI"
        // only appends "I" to the end of "V", therefore
        // increasing trie length by 1
        trie.insert("ČERV");
        trie_len += 4;
        assert_eq!(trie_len, trie.len());

        trie.insert("ČERVI");
        trie_len += 1;
        assert_eq!(trie_len, trie.len());
    }

    #[test]
    fn test_index_to_char() {
        for (index, &letter) in LETTERS.iter().enumerate() {
            // Test that index_to_char and char_to_index are consistently the same if reversed
            assert_eq!(
                TrieNode::index_to_char(index),
                TrieNode::index_to_char(TrieNode::char_to_index(letter))
            );
            assert_eq!(
                TrieNode::char_to_index(letter),
                TrieNode::char_to_index(TrieNode::index_to_char(index))
            );

            // Also test the direct mapping for clarity
            assert_eq!(TrieNode::char_to_index(letter), index);
            assert_eq!(TrieNode::index_to_char(index), letter);
        }
    }

    #[test]
    fn test_chr_to_index() {
        assert_eq!(TrieNode::char_to_index('A'), 0);
        assert_eq!(TrieNode::char_to_index('B'), 1);
        assert_eq!(TrieNode::char_to_index('C'), 2);
        assert_eq!(TrieNode::char_to_index('D'), 3);
        assert_eq!(TrieNode::char_to_index('E'), 4);
        assert_eq!(TrieNode::char_to_index('F'), 5);
        assert_eq!(TrieNode::char_to_index('G'), 6);
        assert_eq!(TrieNode::char_to_index('H'), 7);
        assert_eq!(TrieNode::char_to_index('I'), 8);
        assert_eq!(TrieNode::char_to_index('J'), 9);
        assert_eq!(TrieNode::char_to_index('K'), 10);
        assert_eq!(TrieNode::char_to_index('L'), 11);
        assert_eq!(TrieNode::char_to_index('M'), 12);
        assert_eq!(TrieNode::char_to_index('N'), 13);
        assert_eq!(TrieNode::char_to_index('O'), 14);
        assert_eq!(TrieNode::char_to_index('P'), 15);
        assert_eq!(TrieNode::char_to_index('R'), 16);
        assert_eq!(TrieNode::char_to_index('S'), 17);
        assert_eq!(TrieNode::char_to_index('T'), 18);
        assert_eq!(TrieNode::char_to_index('U'), 19);
        assert_eq!(TrieNode::char_to_index('V'), 20);
        assert_eq!(TrieNode::char_to_index('X'), 21);
        assert_eq!(TrieNode::char_to_index('Y'), 22);
        assert_eq!(TrieNode::char_to_index('Z'), 23);
    }

    #[test]
    fn test_minimize() {
        let mut trie = TrieNode::new();
        trie.insert("POUŠŤ");
        trie.insert("POUŠTI");
        trie.insert("SOUŠŤ");

        let original_len = trie.len();
        let minimized = trie.minimize();

        assert!(minimized.contains("POUŠŤ"));
        assert!(minimized.contains("POUŠTI"));
        assert!(minimized.contains("SOUŠŤ"));
        assert!(!minimized.contains("POUŠ"));
        
        let minimized_len = minimized.len();
        println!("Original nodes: {}, Minimized nodes: {}", original_len, minimized_len);
        assert!(minimized_len < original_len); // Should have fewer nodes
    }
}