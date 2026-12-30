//! Learns the values of letters that stay on the rack and the chances to win from games of the
//! engine against itself. To be run again when the dictionary changes:
//!
//!     cargo run --release -p mentat --bin train -- dictionary/combined.dic mentat/data

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use mentat::leaves::{LeaveModel, WEIGHTS, features};
use mentat::lexicon::Lexicon;
use mentat::moves;
use mentat::outlook::Outlook;
use mentat::rack::{RACK_SIZE, Rack};
use mentat::rng::Rng;
use mentat::state::State;

/// Games in each round. Every round plays with the values from the previous one.
const ROUNDS: [u64; 4] = [10_000, 20_000, 40_000, 100_000];
const OUTLOOK_GAMES: u64 = 60_000;
/// Keeps weights of rare pairs small.
const RIDGE: f64 = 60.0;

/// Sums for the least squares, separately for each number of letters.
struct Sums {
    squares: Vec<f32>,
    products: Vec<f64>,
}

impl Sums {
    fn new() -> Self {
        Sums {
            squares: vec![0.0; WEIGHTS * WEIGHTS],
            products: vec![0.0; WEIGHTS],
        }
    }

    fn add(&mut self, letters: &[u8], result: f32) {
        let mut active = [0; 1 + 6 + 15];
        let mut count = 0;
        features(letters, |feature| {
            active[count] = feature;
            count += 1;
        });
        for &a in &active[..count] {
            self.products[a] += f64::from(result);
            for &b in &active[..count] {
                self.squares[a * WEIGHTS + b] += 1.0;
            }
        }
    }

    /// Solves the normal equations by the Cholesky decomposition.
    fn solve(&self) -> Vec<f64> {
        let n = WEIGHTS;
        let mut a: Vec<f64> = self.squares.iter().map(|&x| f64::from(x)).collect();
        for i in 0..n {
            a[i * n + i] += if i == 0 { 1e-3 } else { RIDGE };
        }
        let mut x = self.products.clone();
        for i in 0..n {
            for j in 0..=i {
                let (row_i, row_j) = (&a[i * n..i * n + j], &a[j * n..j * n + j]);
                let sum: f64 = row_i.iter().zip(row_j).map(|(p, q)| p * q).sum();
                let value = a[i * n + j] - sum;
                a[i * n + j] = if i == j {
                    value.sqrt()
                } else {
                    value / a[j * n + j]
                };
            }
        }
        for i in 0..n {
            let sum: f64 = (0..i).map(|j| a[i * n + j] * x[j]).sum();
            x[i] = (x[i] - sum) / a[i * n + i];
        }
        for i in (0..n).rev() {
            let sum: f64 = (i + 1..n).map(|j| a[j * n + i] * x[j]).sum();
            x[i] = (x[i] - sum) / a[i * n + i];
        }
        x
    }
}

/// Plays games on all processors, `each` gets its own memory `T` in every thread.
fn games<T: Send>(
    count: u64,
    new: impl Fn() -> T + Sync,
    each: impl Fn(&mut T, u64) + Sync,
) -> Vec<T> {
    let next = AtomicU64::new(0);
    let results = Mutex::new(vec![]);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let mut memory = new();
                loop {
                    let game = next.fetch_add(1, Ordering::Relaxed);
                    if game >= count {
                        break;
                    }
                    each(&mut memory, game);
                }
                results.lock().unwrap().push(memory);
            });
        }
    });
    results.into_inner().unwrap()
}

fn learn_leaves(lexicon: &Lexicon, model: &LeaveModel, round: u64, count: u64) -> LeaveModel {
    let new = || (0..RACK_SIZE).map(|_| Sums::new()).collect::<Vec<_>>();
    let results = games(count, new, |sums, game| {
        let mut rng = Rng::new(round << 32 | game);
        let mut state = State::new(&mut rng);
        while !state.ended && state.bag.len() >= RACK_SIZE {
            // what would a random rack bring here?
            let mut tiles = state.bag.clone();
            tiles.extend(state.racks[state.turn].tiles());
            rng.shuffle(&mut tiles);
            let tiles = &tiles[..RACK_SIZE];
            let mut sample = state.clone();
            sample.racks[sample.turn] = tiles.iter().copied().collect::<Rack>();
            let mut best = None;
            let leaves = sample.leaves(model);
            moves::find(
                lexicon,
                &sample.board,
                &sample.racks[sample.turn],
                &leaves,
                &mut best,
            );
            let result = best.map_or(0.0, |best| best.equity);
            for (size, sums) in sums.iter_mut().enumerate() {
                sums.add(&tiles[..size], result);
                if (1..6).contains(&size) {
                    sums.add(&tiles[RACK_SIZE - size..], result);
                }
            }

            let (action, _) = state.best(lexicon, model);
            state.apply(lexicon, &action, &mut rng);
        }
    });

    let mut total = new();
    for sums in results {
        for (to, from) in total.iter_mut().zip(sums) {
            to.squares
                .iter_mut()
                .zip(from.squares)
                .for_each(|(a, b)| *a += b);
            to.products
                .iter_mut()
                .zip(from.products)
                .for_each(|(a, b)| *a += b);
        }
    }
    let average = total[0].products[0] / f64::from(total[0].squares[0]);
    println!("  a turn brings {average:.2} points with the letters that stay");
    let mut learnt = LeaveModel::zero();
    std::thread::scope(|scope| {
        let solutions: Vec<_> = total[1..]
            .iter()
            .map(|sums| scope.spawn(|| sums.solve()))
            .collect();
        for (size, solution) in solutions.into_iter().enumerate() {
            let weights = solution.join().unwrap();
            let target = learnt.weights_mut(size + 1);
            target
                .iter_mut()
                .zip(weights)
                .for_each(|(to, from)| *to = from as f32);
            target[0] -= average as f32;
        }
    });
    learnt
}

fn learn_outlook(lexicon: &Lexicon, model: &LeaveModel) -> Outlook {
    // number of samples, sum of the gains, sum of their squares
    let results = games(
        OUTLOOK_GAMES,
        || [(0.0, 0.0, 0.0); 94],
        |sums, game| {
            let mut rng = Rng::new(99 << 32 | game);
            let mut state = State::new(&mut rng);
            let mut seen = vec![];
            while !state.ended {
                let player = state.turn;
                let unseen = state.bag.len() + state.racks[1 - player].len();
                seen.push((player, unseen, state.lead(player)));
                let (action, _) = state.best(lexicon, model);
                state.apply(lexicon, &action, &mut rng);
            }
            for (player, unseen, lead) in seen {
                let gain = f64::from(state.lead(player) - lead);
                let sum = &mut sums[unseen];
                *sum = (sum.0 + 1.0, sum.1 + gain, sum.2 + gain * gain);
            }
        },
    );
    let mut total = [(1e-9, 0.0, 0.0); 94];
    for sums in results {
        for (to, from) in total.iter_mut().zip(sums) {
            *to = (to.0 + from.0, to.1 + from.1, to.2 + from.2);
        }
    }
    // neighbours have similar values, together they are less noisy
    Outlook::new(std::array::from_fn(|i| {
        let near = &total[i.saturating_sub(2)..(i + 3).min(94)];
        let (n, sum, squares) = near
            .iter()
            .fold((0.0, 0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
        let mean = sum / n;
        (
            mean as f32,
            (squares / n - mean * mean).max(1.0).sqrt() as f32,
        )
    }))
}

fn main() -> std::io::Result<()> {
    let mut arguments = std::env::args().skip(1);
    let (Some(dictionary), Some(target)) = (arguments.next(), arguments.next()) else {
        eprintln!("usage: train DICTIONARY FOLDER");
        std::process::exit(2);
    };
    let lexicon = Lexicon::new(std::fs::read_to_string(dictionary)?.lines());
    let mut model = LeaveModel::zero();
    for (round, count) in ROUNDS.into_iter().enumerate() {
        let start = Instant::now();
        println!("round {}: {count} games", round + 1);
        model = learn_leaves(&lexicon, &model, round as u64 + 1, count);
        println!("  {:.0} s", start.elapsed().as_secs_f32());
    }
    let outlook = learn_outlook(&lexicon, &model);
    std::fs::create_dir_all(&target)?;
    std::fs::write(format!("{target}/leaves.bin"), model.to_bytes())?;
    std::fs::write(format!("{target}/outlook.bin"), outlook.to_bytes())?;

    for rack in [
        "*", "S", "E", "A", "O", "Ř", "X", "Ď", "Ú", "Ť", "EE", "OO", "AEO", "KRT", "**", "OVAT",
        "AEIOU", "NOVAT", "NEJST",
    ] {
        let tiles: Vec<u8> = Rack::parse(rack).tiles().collect();
        println!("{rack:>6} {:6.1}", model.value(&tiles));
    }
    for unseen in [93, 60, 30, 14, 7, 3] {
        println!(
            "{unseen} unseen, equal score: {:.0} %",
            100.0 * outlook.chance(0.0, unseen)
        );
    }
    Ok(())
}
