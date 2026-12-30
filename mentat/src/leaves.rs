//! What the letters that stay on the rack are worth.

use crate::letters::NUM_LETTERS;
use crate::rack::{RACK_SIZE, Rack};

const PAIRS: usize = NUM_LETTERS * (NUM_LETTERS + 1) / 2;
/// Every letter and every pair of letters has a weight, and one is always there.
pub const WEIGHTS: usize = 1 + NUM_LETTERS + PAIRS;

/// Weights for each number of letters that stay (0 to 6), learnt from games of the engine against
/// itself: how much more than usual the next move brought with these letters.
pub struct LeaveModel {
    weights: Vec<[f32; WEIGHTS]>,
}

/// Position of the weight of a pair.
fn pair(a: u8, b: u8) -> usize {
    let (low, high) = (a.min(b) as usize, a.max(b) as usize);
    1 + NUM_LETTERS + high * (high + 1) / 2 + low
}

/// Calls `f` with the position of each weight that belongs to the letters.
pub fn features(tiles: &[u8], mut f: impl FnMut(usize)) {
    f(0);
    for (i, &tile) in tiles.iter().enumerate() {
        f(1 + tile as usize);
        for &other in &tiles[..i] {
            f(pair(tile, other));
        }
    }
}

impl LeaveModel {
    /// Letters that stay don't matter.
    pub fn zero() -> Self {
        LeaveModel {
            weights: vec![[0.0; WEIGHTS]; RACK_SIZE],
        }
    }

    /// The learnt weights, little-endian numbers one after another.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != RACK_SIZE * WEIGHTS * size_of::<f32>() {
            return None;
        }
        let mut model = Self::zero();
        let (numbers, _) = bytes.as_chunks();
        for (weight, bytes) in model.weights.iter_mut().flatten().zip(numbers) {
            *weight = f32::from_le_bytes(*bytes);
        }
        Some(model)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let weights = self.weights.iter().flatten();
        weights.flat_map(|weight| weight.to_le_bytes()).collect()
    }

    pub fn weights_mut(&mut self, letters: usize) -> &mut [f32; WEIGHTS] {
        &mut self.weights[letters]
    }

    pub fn value(&self, tiles: &[u8]) -> f32 {
        let Some(weights) = self.weights.get(tiles.len()) else {
            return 0.0; // nothing was played
        };
        let mut value = 0.0;
        features(tiles, |feature| value += weights[feature]);
        value
    }
}

/// Values of everything that can stay of one rack. Each combination has an index, which changes
/// by a fixed step with each letter.
pub struct RackLeaves {
    values: [f32; 1 << RACK_SIZE],
    steps: [u8; NUM_LETTERS],
    full: usize,
}

impl RackLeaves {
    pub fn new(model: &LeaveModel, rack: &Rack) -> Self {
        let mut leaves = Self::zero(rack);
        let mut tiles = [0; RACK_SIZE];
        for index in 0..=leaves.full {
            let count = leaves.letters(rack, index, &mut tiles);
            leaves.values[index] = model.value(&tiles[..count]);
        }
        leaves
    }

    /// For the end of the game, when no more letters are drawn.
    pub fn zero(rack: &Rack) -> Self {
        let mut steps = [0; NUM_LETTERS];
        let mut size = 1;
        for (letter, count) in rack.different() {
            steps[letter as usize] = size as u8;
            size *= count as usize + 1;
        }
        RackLeaves {
            values: [0.0; 1 << RACK_SIZE],
            steps,
            full: size - 1,
        }
    }

    /// Fills in the letters of an index and returns how many there are.
    pub fn letters(&self, rack: &Rack, index: usize, tiles: &mut [u8; RACK_SIZE]) -> usize {
        let mut length = 0;
        for (letter, count) in rack.different() {
            let step = self.steps[letter as usize] as usize;
            for _ in 0..index / step % (count as usize + 1) {
                tiles[length] = letter;
                length += 1;
            }
        }
        length
    }

    /// Index of the whole rack.
    pub fn full(&self) -> usize {
        self.full
    }
    #[inline]
    pub fn step(&self, letter: u8) -> usize {
        self.steps[letter as usize] as usize
    }
    #[inline]
    pub fn value(&self, index: usize) -> f32 {
        self.values[index]
    }
    pub fn set(&mut self, index: usize, value: f32) {
        self.values[index] = value;
    }
}
