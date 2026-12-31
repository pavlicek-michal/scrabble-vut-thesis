//! Monte Carlo: tries each candidate with many random racks of the opponent and orders of the
//! bag, lets both players answer and compares what happened. All candidates get the same luck,
//! and those that are clearly worse are soon left out.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use crate::board::Board;
use crate::leaves::LeaveModel;
use crate::lexicon::Lexicon;
use crate::outlook::Outlook;
use crate::rack::{RACK_SIZE, Rack};
use crate::rng::Rng;
use crate::state::{Action, State};

/// Turns played after the candidate: an answer and the next own move.
const TURNS: usize = 2;
/// With fewer letters in the bag games are played to the end.
const PLAY_OUT: usize = 7;
/// Tries of every candidate between two comparisons.
const ROUND: usize = 60;
/// Tries that are finished even when there is no time left.
const MIN_TRIES: usize = 10;
/// A candidate is left out when it is worse than the best one by this many standard errors.
const CERTAINTY: f64 = 3.0;

pub struct Simulation<'a> {
    pub lexicon: &'a Lexicon,
    pub model: &'a LeaveModel,
    pub outlook: &'a Outlook,
    pub board: &'a Board,
    pub rack: Rack,
    /// Letters in the bag and on the opponent's rack.
    pub unseen: &'a [u8],
    /// Points of the player on turn minus the opponent's.
    pub lead: i32,
    pub scoreless: u8,
    pub deadline: Instant,
    pub threads: usize,
    pub tries: usize,
}

/// Average results of a candidate.
#[derive(Clone, Copy, Debug, Default)]
pub struct Outcome {
    /// Gained points minus the opponent's, with the values of letters that stay.
    pub points: f64,
    /// Chance to win from 0 to 1.
    pub chance: f64,
    /// Standard error of the difference in points from the best candidate.
    pub error: f64,
    pub tries: usize,
}

impl Simulation<'_> {
    /// The first `keep` candidates are never left out.
    pub fn run(&self, candidates: &[Action], keep: usize) -> Vec<Outcome> {
        let mut results: Vec<Vec<(f32, f32)>> = vec![vec![]; candidates.len()];
        let mut active: Vec<usize> = (0..candidates.len()).collect();
        let mut done = 0;
        while done < self.tries && (done == 0 || Instant::now() < self.deadline) {
            let round = ROUND.min(self.tries - done);
            for tried in self.round(candidates, &active, done, round) {
                for (&candidate, result) in active.iter().zip(tried) {
                    results[candidate].push(result);
                }
            }
            done += round;

            let average = |candidate: usize| mean(results[candidate].iter().map(|r| r.0));
            let Some(&best) = active
                .iter()
                .max_by(|&&a, &&b| average(a).total_cmp(&average(b)))
            else {
                break;
            };
            active.retain(|&candidate| {
                candidate < keep
                    || candidate == best
                    || !is_worse(&results[candidate], &results[best])
            });
            if active.iter().all(|&candidate| candidate == best) {
                break;
            }
        }
        let average = |candidate: usize| mean(results[candidate].iter().map(|r| r.0));
        let best = active
            .into_iter()
            .max_by(|&a, &b| average(a).total_cmp(&average(b)));
        best.map_or(vec![], |best| {
            let judged = results.iter();
            judged.map(|own| outcome(own, &results[best])).collect()
        })
    }

    /// Results of the active candidates in each of the tries.
    fn round(
        &self,
        candidates: &[Action],
        active: &[usize],
        first: usize,
        count: usize,
    ) -> Vec<Vec<(f32, f32)>> {
        let next = AtomicUsize::new(first);
        let work = || {
            let mut found = vec![];
            loop {
                let number = next.fetch_add(1, Ordering::Relaxed);
                let late = number >= first + MIN_TRIES && Instant::now() >= self.deadline;
                if number >= first + count || late {
                    return found;
                }
                let start = self.deal(number);
                let results = active
                    .iter()
                    .map(|&candidate| self.play(&start, &candidates[candidate], number))
                    .collect::<Vec<_>>();
                found.push((number, results));
            }
        };
        let mut found: Vec<_> = std::thread::scope(|scope| {
            let threads: Vec<_> = (0..self.threads).map(|_| scope.spawn(work)).collect();
            threads
                .into_iter()
                .filter_map(|thread| thread.join().ok())
                .flatten()
                .collect()
        });
        found.sort_by_key(|(number, _)| *number);
        found.into_iter().map(|(_, results)| results).collect()
    }

    /// Deals the unseen letters at random.
    fn deal(&self, number: usize) -> State {
        let mut bag = self.unseen.to_vec();
        Rng::new(number as u64).shuffle(&mut bag);
        let opponent = bag.split_off(bag.len() - bag.len().min(RACK_SIZE));
        State {
            board: self.board.clone(),
            racks: [self.rack, opponent.into_iter().collect()],
            scores: [0; 2],
            turn: 0,
            bag,
            scoreless: self.scoreless,
            ended: false,
        }
    }

    fn play(&self, start: &State, action: &Action, number: usize) -> (f32, f32) {
        let mut rng = Rng::new(!number as u64);
        let mut state = start.clone();
        let mut kept = [0.0; 2];
        state.apply(self.lexicon, action, &mut rng);
        let mut turns = 0;
        while !state.ended && (turns < TURNS || state.bag.len() < PLAY_OUT) {
            let player = state.turn;
            let (action, value) = state.best(self.lexicon, self.model);
            kept[player] = value;
            state.apply(self.lexicon, &action, &mut rng);
            turns += 1;
        }

        let gained = state.lead(0) as f32;
        if state.ended {
            let chance = match (self.lead + state.lead(0)).signum() {
                1 => 1.0,
                0 => 0.5,
                _ => 0.0,
            };
            return (gained, chance);
        }
        let points = gained + kept[0] - kept[1];
        let lead = points + self.lead as f32;
        let unseen = |player: usize| state.bag.len() + state.racks[1 - player].len();
        let chance = if state.turn == 0 {
            self.outlook.chance(lead, unseen(0))
        } else {
            1.0 - self.outlook.chance(-lead, unseen(1))
        };
        (points, chance)
    }
}

/// A candidate that was left out early had other luck than the best one in the end. So it is
/// compared with the best one only in the tries that both had.
fn outcome(results: &[(f32, f32)], best: &[(f32, f32)]) -> Outcome {
    let average = |of: &[(f32, f32)]| (mean(of.iter().map(|r| r.0)), mean(of.iter().map(|r| r.1)));
    let (own, whole) = (average(results), average(best));
    let shared = average(&best[..results.len().min(best.len())]);
    Outcome {
        points: whole.0 - (shared.0 - own.0),
        chance: (whole.1 - (shared.1 - own.1)).clamp(0.0, 1.0),
        error: difference(results, best).1,
        tries: results.len(),
    }
}

fn mean(values: impl ExactSizeIterator<Item = f32>) -> f64 {
    let count = values.len().max(1) as f64;
    values.map(f64::from).sum::<f64>() / count
}

/// By how many points is the best one better in the same tries, and the standard error of that.
fn difference(results: &[(f32, f32)], best: &[(f32, f32)]) -> (f64, f64) {
    let count = results.len().min(best.len()).max(1) as f64;
    let differences = || best.iter().zip(results).map(|(a, b)| f64::from(a.0 - b.0));
    let mean = differences().sum::<f64>() / count;
    let variance = differences().map(|d| (d - mean).powi(2)).sum::<f64>() / (count - 1.0).max(1.0);
    (mean, (variance / count).sqrt())
}

fn is_worse(results: &[(f32, f32)], best: &[(f32, f32)]) -> bool {
    let (mean, error) = difference(results, best);
    mean > CERTAINTY * error
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luck_of_the_first_tries_does_not_help() {
        // the best one was also lucky at first
        let best = [(40.0, 0.8), (40.0, 0.8), (10.0, 0.4), (10.0, 0.4)];
        let left_out = outcome(&[(30.0, 0.7), (30.0, 0.7)], &best);
        assert!((left_out.points - 15.0).abs() < 1e-4);
        assert!((left_out.chance - 0.5).abs() < 1e-4);
        assert!((outcome(&best, &best).points - 25.0).abs() < 1e-4);
        assert!(outcome(&best, &best).error < 1e-9);
    }

    #[test]
    fn knows_how_sure_the_difference_is() {
        let best = [(10.0, 0.5), (20.0, 0.5), (10.0, 0.5), (20.0, 0.5)];
        let steady = best.map(|(points, chance)| (points - 3.0, chance));
        assert!(outcome(&steady, &best).error < 1e-6);
        let wild = [(20.0, 0.5), (10.0, 0.5), (4.0, 0.5), (14.0, 0.5)];
        let (mean, error) = difference(&wild, &best);
        assert!((mean - 3.0).abs() < 1e-6 && error > 4.0);
    }
}
