//! The chance to win in the middle of a game.

/// Unseen letters: in the bag and on the opponent's rack.
const MAX_UNSEEN: usize = 93;

/// For each number of unseen letters: how many points the player on turn gains on average till
/// the end of the game, and the standard deviation. Learnt with the values of letters.
pub struct Outlook {
    table: [(f32, f32); MAX_UNSEEN + 1],
}

impl Outlook {
    pub fn new(table: [(f32, f32); MAX_UNSEEN + 1]) -> Self {
        Outlook { table }
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != (MAX_UNSEEN + 1) * 8 {
            return None;
        }
        let number = |i: usize| f32::from_le_bytes(bytes[i..i + 4].try_into().unwrap_or_default());
        Some(Outlook {
            table: std::array::from_fn(|i| (number(8 * i), number(8 * i + 4))),
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let numbers = self.table.iter().flat_map(|&(gain, spread)| [gain, spread]);
        numbers.flat_map(f32::to_le_bytes).collect()
    }

    /// Chance of the player on turn. `lead` counts also the values of letters.
    pub fn chance(&self, lead: f32, unseen: usize) -> f32 {
        let (gain, deviation) = self.table[unseen.min(MAX_UNSEEN)];
        normal((lead + gain) / deviation.max(1.0))
    }
}

/// Cumulative distribution of the normal distribution (Abramowitz and Stegun 26.2.17).
fn normal(x: f32) -> f32 {
    let t = 1.0 / (1.0 + 0.231_641_9 * x.abs());
    let series = t
        * (0.319_381_53
            + t * (-0.356_563_78 + t * (1.781_477_9 + t * (-1.821_255_9 + t * 1.330_274_5))));
    let tail = 0.398_942_3 * (-x * x / 2.0).exp() * series;
    if x > 0.0 { 1.0 - tail } else { tail }
}

#[cfg(test)]
mod tests {
    #[test]
    fn normal_distribution() {
        for (x, expected) in [(0.0, 0.5), (1.0, 0.8413), (-1.96, 0.025), (6.0, 1.0)] {
            assert!((super::normal(x) - expected).abs() < 1e-3);
        }
    }
}
