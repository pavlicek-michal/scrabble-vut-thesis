//! The dictionary as a minimal GADDAG.
//!
//! A GADDAG holds every word once for each of its letters: from that letter backwards to the
//! start and, after a separator, forwards to the end. "ÚKOL" is there as ÚᐧKOL, KÚᐧOL, OKÚᐧL and
//! LOKÚ, so words can be built from any square in both directions. Equal endings are shared,
//! which makes it hundreds of times smaller than a tree.

use crate::letters::{JOKER, NUM_LETTERS, index_of};

/// Longer words don't fit on the board.
const MAX_LENGTH: usize = 15;
/// Bit of the separator in `Lexicon::children`; jokers aren't in words, so their index is free.
pub const SEPARATOR: u8 = JOKER;
const WORD: u32 = 1 << 31;

/// Offset of a node.
pub type Node = u32;

/// Nodes one after another: two numbers with a bit for each child, then an arc to each child in
/// the order of the bits. An arc is the offset of the child and a bit saying that a word ends.
pub struct Lexicon {
    data: Vec<u32>,
    root: Node,
    words: usize,
}

#[derive(Clone, Copy)]
pub struct Arc(u32);

impl Arc {
    #[inline]
    pub fn is_word(self) -> bool {
        self.0 & WORD != 0
    }
    #[inline]
    pub fn node(self) -> Node {
        self.0 & !WORD
    }
}

impl Lexicon {
    /// Words with other than Czech letters, or too long for the board, are left out.
    pub fn new<'a>(words: impl IntoIterator<Item = &'a str>) -> Self {
        let mut list: Vec<([u8; MAX_LENGTH], u8)> = vec![];
        'words: for word in words {
            let mut letters = [0; MAX_LENGTH];
            let mut length = 0;
            for letter in word.trim().chars().flat_map(char::to_uppercase) {
                match index_of(letter) {
                    Some(index) if index != JOKER && length < MAX_LENGTH => letters[length] = index,
                    _ => continue 'words,
                }
                length += 1;
            }
            if length >= 2 {
                list.push((letters, length as u8));
            }
        }
        list.sort_unstable();
        list.dedup();

        let mut builder = Builder::new();
        // one starting letter after another, so that not all the variants are in memory at once
        let mut variants: Vec<[u8; MAX_LENGTH + 1]> = vec![];
        for first in 0..JOKER {
            variants.clear();
            for (letters, length) in &list {
                let word = &letters[..*length as usize];
                for at in (0..word.len()).filter(|&at| word[at] == first) {
                    // zero is the end, so letters are moved by one
                    let mut variant = [0; MAX_LENGTH + 1];
                    for (to, from) in (0..=at).rev().enumerate() {
                        variant[to] = word[from] + 1;
                    }
                    if at + 1 < word.len() {
                        variant[at + 1] = SEPARATOR + 1;
                        for from in at + 1..word.len() {
                            variant[from + 1] = word[from] + 1;
                        }
                    }
                    variants.push(variant);
                }
            }
            variants.sort_unstable();
            for variant in &variants {
                builder.insert(variant);
            }
        }
        let (data, root) = builder.finish();
        Lexicon {
            data,
            root,
            words: list.len(),
        }
    }

    pub fn root(&self) -> Node {
        self.root
    }

    /// Number of words.
    pub fn len(&self) -> usize {
        self.words
    }

    pub fn is_empty(&self) -> bool {
        self.words == 0
    }

    /// Memory taken by the graph in bytes.
    pub fn size(&self) -> usize {
        self.data.len() * size_of::<u32>()
    }

    /// Letters that can follow, one bit for each.
    #[inline]
    pub fn children(&self, node: Node) -> u64 {
        let node = node as usize;
        u64::from(self.data[node]) | u64::from(self.data[node + 1]) << 32
    }

    /// The arc of a letter that is among `children`.
    #[inline]
    pub fn arc(&self, node: Node, children: u64, letter: u8) -> Arc {
        let before = children & ((1 << letter) - 1);
        Arc(self.data[node as usize + 2 + before.count_ones() as usize])
    }

    #[inline]
    pub fn step(&self, node: Node, letter: u8) -> Option<Arc> {
        let children = self.children(node);
        (children >> letter & 1 != 0).then(|| self.arc(node, children, letter))
    }

    /// Letters that end a word when they follow.
    pub fn endings(&self, node: Node) -> u64 {
        let children = self.children(node);
        let mut result = 0;
        let mut rest = children & !(1 << SEPARATOR);
        while rest != 0 {
            let letter = rest.trailing_zeros() as u8;
            rest &= rest - 1;
            if self.arc(node, children, letter).is_word() {
                result |= 1 << letter;
            }
        }
        result
    }

    /// Is it a word? Any case, no jokers.
    pub fn contains(&self, word: &str) -> bool {
        let mut node = self.root;
        let mut is_word = false;
        for letter in word.chars().rev().flat_map(char::to_uppercase) {
            let arc = index_of(letter)
                .filter(|&index| index != JOKER)
                .and_then(|index| self.step(node, index));
            let Some(arc) = arc else { return false };
            is_word = arc.is_word();
            node = arc.node();
        }
        is_word
    }
}

/// Builds the minimal graph from sorted sequences: once a branch can't change any more, it is
/// replaced by an equal one that is already stored.
struct Builder {
    data: Vec<u32>,
    /// Hash table of the offsets of stored nodes.
    stored: Vec<u32>,
    count: usize,
    /// The branch of the last sequence: children of the node at each depth.
    branch: Vec<([u32; NUM_LETTERS], u64)>,
    last: [u8; MAX_LENGTH + 1],
    depth: usize,
    /// Does a word end at the given depth of the branch?
    ends: [bool; MAX_LENGTH + 2],
}

impl Builder {
    fn new() -> Self {
        Builder {
            data: vec![0, 0], // the node without children is at zero
            stored: vec![0; 1 << 16],
            count: 0,
            branch: vec![([0; NUM_LETTERS], 0); MAX_LENGTH + 2],
            last: [0; MAX_LENGTH + 1],
            depth: 0,
            ends: [false; MAX_LENGTH + 2],
        }
    }

    fn insert(&mut self, sequence: &[u8; MAX_LENGTH + 1]) {
        let common = (0..=MAX_LENGTH)
            .find(|&i| sequence[i] != self.last[i] || sequence[i] == 0)
            .unwrap_or(MAX_LENGTH + 1);
        self.close(common);
        self.depth = sequence
            .iter()
            .position(|&letter| letter == 0)
            .unwrap_or(MAX_LENGTH + 1);
        self.ends[self.depth] = true;
        self.last = *sequence;
    }

    /// Stores the nodes of the branch deeper than `depth`.
    fn close(&mut self, depth: usize) {
        while self.depth > depth {
            let node = self.store(self.depth);
            let word = if self.ends[self.depth] { WORD } else { 0 };
            self.ends[self.depth] = false;
            self.depth -= 1;
            let letter = self.last[self.depth] - 1;
            let (arcs, children) = &mut self.branch[self.depth];
            arcs[letter as usize] = node | word;
            *children |= 1 << letter;
        }
    }

    fn store(&mut self, depth: usize) -> Node {
        let (arcs, children) = self.branch[depth];
        self.branch[depth].1 = 0;
        if children == 0 {
            return 0;
        }
        let start = self.data.len();
        self.data.push(children as u32);
        self.data.push((children >> 32) as u32);
        let mut rest = children;
        while rest != 0 {
            self.data.push(arcs[rest.trailing_zeros() as usize]);
            rest &= rest - 1;
        }
        let length = self.data.len() - start;

        if self.count * 2 > self.stored.len() {
            self.grow();
        }
        let mask = self.stored.len() - 1;
        let mut slot = hash(&self.data[start..]) & mask;
        while self.stored[slot] != 0 {
            let other = self.stored[slot] as usize;
            if other + length <= start && self.data[other..other + length] == self.data[start..] {
                self.data.truncate(start);
                return other as Node;
            }
            slot = (slot + 1) & mask;
        }
        self.stored[slot] = start as u32;
        self.count += 1;
        start as Node
    }

    fn grow(&mut self) {
        let old = std::mem::take(&mut self.stored);
        self.stored = vec![0; old.len() * 2];
        let mask = self.stored.len() - 1;
        for start in old.into_iter().filter(|&start| start != 0) {
            let at = start as usize;
            let arcs = (self.data[at].count_ones() + self.data[at + 1].count_ones()) as usize;
            let mut slot = hash(&self.data[at..at + 2 + arcs]) & mask;
            while self.stored[slot] != 0 {
                slot = (slot + 1) & mask;
            }
            self.stored[slot] = start;
        }
    }

    fn finish(mut self) -> (Vec<u32>, Node) {
        self.close(0);
        let root = self.store(0);
        self.data.shrink_to_fit();
        (self.data, root)
    }
}

fn hash(node: &[u32]) -> usize {
    let mixed = node.iter().fold(0u64, |hash, &value| {
        (hash.rotate_left(5) ^ u64::from(value)).wrapping_mul(0x517c_c1b7_2722_0a95)
    });
    (mixed ^ mixed >> 32) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_exactly_the_given_words() {
        let words = ["úkol", "kolo", "okolo", "kolotoč", "ho", "hoch"];
        let lexicon = Lexicon::new(words.into_iter().chain(["kolo", "x", "señor", "a-b"]));
        assert_eq!(lexicon.len(), words.len());
        assert!(words.iter().all(|word| lexicon.contains(word)));
        for wrong in ["", "k", "kol", "olok", "kolotoče", "señor", "*o", "KOLOL"] {
            assert!(!lexicon.contains(wrong), "{wrong}");
        }
    }

    #[test]
    fn shares_equal_endings() {
        let words: Vec<String> = ["mal", "bíl", "zlobil", "volil", "nosil"]
            .iter()
            .flat_map(|stem| ["", "a", "o", "i", "y"].map(|end| format!("{stem}{end}")))
            .collect();
        let lexicon = Lexicon::new(words.iter().map(String::as_str));
        assert!(words.iter().all(|word| lexicon.contains(word)));
        let letters: usize = words.iter().map(|w| w.chars().count().pow(2)).sum();
        assert!(lexicon.data.len() < letters / 2);
    }
}
