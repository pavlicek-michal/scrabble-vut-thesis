//! Letters of a player.

use crate::letters::{JOKER, LETTERS, NUM_LETTERS, VALUES, index_of};

pub const RACK_SIZE: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rack {
    counts: [u8; NUM_LETTERS],
    /// A bit for each letter that is there.
    letters: u64,
}

impl Default for Rack {
    fn default() -> Self {
        Rack {
            counts: [0; NUM_LETTERS],
            letters: 0,
        }
    }
}

impl Rack {
    /// Unknown characters are skipped.
    pub fn parse(text: &str) -> Self {
        text.chars().filter_map(index_of).collect()
    }

    #[inline]
    pub fn count(&self, letter: u8) -> u8 {
        self.counts[letter as usize]
    }

    #[inline]
    pub fn letters(&self) -> u64 {
        self.letters
    }

    pub fn is_empty(&self) -> bool {
        self.letters == 0
    }

    pub fn len(&self) -> usize {
        self.different().map(|(_, count)| count as usize).sum()
    }

    #[inline]
    pub fn add(&mut self, letter: u8) {
        self.counts[letter as usize] += 1;
        self.letters |= 1 << letter;
    }

    #[inline]
    pub fn remove(&mut self, letter: u8) {
        let count = &mut self.counts[letter as usize];
        *count -= 1;
        if *count == 0 {
            self.letters &= !(1 << letter);
        }
    }

    /// Letters with their counts.
    pub fn different(&self) -> impl Iterator<Item = (u8, u8)> + '_ {
        let mut rest = self.letters;
        std::iter::from_fn(move || {
            let letter = (rest != 0).then(|| rest.trailing_zeros() as u8)?;
            rest &= rest - 1;
            Some((letter, self.count(letter)))
        })
    }

    /// Every tile.
    pub fn tiles(&self) -> impl Iterator<Item = u8> + '_ {
        self.different()
            .flat_map(|(letter, count)| std::iter::repeat_n(letter, count as usize))
    }

    /// Points of all the letters.
    pub fn points(&self) -> i32 {
        self.different()
            .map(|(letter, count)| i32::from(VALUES[letter as usize]) * i32::from(count))
            .sum()
    }

    pub fn has_joker(&self) -> bool {
        self.count(JOKER) > 0
    }
}

impl FromIterator<u8> for Rack {
    fn from_iter<T: IntoIterator<Item = u8>>(tiles: T) -> Self {
        let mut rack = Rack::default();
        for tile in tiles {
            rack.add(tile);
        }
        rack
    }
}

impl std::fmt::Display for Rack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.tiles()
            .try_for_each(|tile| write!(f, "{}", LETTERS[tile as usize]))
    }
}
