//! Lets two strategies play against each other. Every deal is played twice with swapped sides, so
//! that nobody has better luck.
//!
//!     cargo run --release -p mentat --bin duel -- dictionary/combined.dic static greedy 1000
//!
//! Strategies: casual, amateur, greedy, static, deep and win (deep, but chooses by the chance to win). The last two
//! can have a number of tries, like deep:200.

use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use mentat::board::{EMPTY, SIZE};
use mentat::engine::{Choice, Effort, Engine, Position, Strategy};
use mentat::letters::{JOKER_FLAG, LETTERS};
use mentat::moves;
use mentat::rack::Rack;
use mentat::rng::Rng;
use mentat::state::{Action, State};

const TIME: Duration = Duration::from_secs(2);

#[derive(Clone, Copy)]
struct Player {
    strategy: Strategy,
    tries: usize,
    by_chance: bool,
}

#[derive(Default, Clone, Copy)]
struct Record {
    wins: u32,
    draws: u32,
    points: i64,
    bingos: u32,
    moves: u32,
    time: f64,
    slowest: f64,
}

fn parse(text: &str) -> Option<Player> {
    let (name, tries) = text.split_once(':').unwrap_or((text, "300"));
    let strategy = match name {
        "casual" => Strategy::Casual,
        "amateur" => Strategy::Amateur,
        "greedy" => Strategy::Greedy,
        "static" => Strategy::Static,
        "deep" | "win" => Strategy::Deep,
        _ => return None,
    };
    let tries = tries.parse().ok()?;
    let by_chance = name == "win";
    Some(Player {
        strategy,
        tries,
        by_chance,
    })
}

fn position(state: &State) -> Position {
    let player = state.turn;
    let letter = |tile: u8| LETTERS[(tile & !JOKER_FLAG) as usize];
    let board = std::array::from_fn(|row| {
        std::array::from_fn(|col| match state.board.sides[0].tiles[row * SIZE + col] {
            EMPTY => '.',
            tile if tile & JOKER_FLAG != 0 => letter(tile).to_lowercase().next().unwrap_or('.'),
            tile => letter(tile),
        })
    });
    let mut unseen: Vec<u8> = state.bag.clone();
    unseen.extend(state.racks[1 - player].tiles());
    unseen.sort_unstable(); // the order of the bag is a secret
    Position {
        board,
        rack: state.racks[player].to_string(),
        unseen: unseen.into_iter().map(letter).collect(),
        lead: state.lead(player),
        scoreless: state.scoreless,
    }
}

/// Finds the action in the state, where moves have their own form.
fn action(engine: &Engine, state: &State, choice: &Choice) -> Action {
    match choice {
        Choice::Pass => Action::Pass,
        Choice::Exchange(letters) => Action::Exchange(Rack::parse(letters)),
        Choice::Play(tiles) => {
            let mut plays: Vec<moves::Move> = vec![];
            let rack = &state.racks[state.turn];
            let leaves = mentat::leaves::RackLeaves::zero(rack);
            moves::find(engine.lexicon(), &state.board, rack, &leaves, &mut plays);
            let found = plays.into_iter().find(|play| {
                play.placed as usize == tiles.len()
                    && play.placed().zip(tiles).all(|((position, tile), wanted)| {
                        let line = play.line as usize;
                        let place = if play.vertical {
                            (position, line)
                        } else {
                            (line, position)
                        };
                        place == (wanted.row, wanted.col)
                            && LETTERS[(tile & !JOKER_FLAG) as usize] == wanted.letter
                            && (tile & JOKER_FLAG != 0) == wanted.joker
                    })
            });
            found.map_or(Action::Pass, Action::Play)
        }
    }
}

fn play(engine: &Engine, players: [Player; 2], seed: u64) -> [Record; 2] {
    let mut rng = Rng::new(seed);
    let mut state = State::new(&mut rng);
    let mut records = [Record::default(); 2];
    while !state.ended {
        let turn = state.turn;
        let player = players[turn];
        let effort = Effort {
            time: TIME,
            threads: 1,
            tries: player.tries,
        };
        let start = Instant::now();
        let found = engine.find(&position(&state), player.strategy, effort, None);
        let time = start.elapsed().as_secs_f64();
        let best = found
            .iter()
            .max_by(|a, b| a.prospect().total_cmp(&b.prospect()))
            .filter(|_| player.by_chance)
            .unwrap_or(&found[0]);
        let action = action(engine, &state, &best.choice);
        let record = &mut records[turn];
        record.moves += 1;
        record.time += time;
        record.slowest = record.slowest.max(time);
        record.bingos += u32::from(matches!(action, Action::Play(play) if play.placed == 7));
        state.apply(engine.lexicon(), &action, &mut rng);
    }
    for (player, record) in records.iter_mut().enumerate() {
        record.points = i64::from(state.scores[player]);
        record.wins = u32::from(state.lead(player) > 0);
        record.draws = u32::from(state.lead(player) == 0);
    }
    records
}

fn main() -> std::io::Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [dictionary, first, second, games] = arguments.as_slice() else {
        eprintln!("usage: duel DICTIONARY STRATEGY STRATEGY GAMES");
        std::process::exit(2);
    };
    let (Some(first), Some(second), Ok(games)) =
        (parse(first), parse(second), games.parse::<u64>())
    else {
        eprintln!("strategies: casual, amateur, greedy, static, deep, win, deep:TRIES, win:TRIES");
        std::process::exit(2);
    };
    let engine = Engine::load(Path::new(dictionary))?;
    let next = AtomicU64::new(0);
    let total = Mutex::new([Record::default(); 2]);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let game = next.fetch_add(1, Ordering::Relaxed);
                    if game >= games {
                        break;
                    }
                    let swapped = game % 2 == 1;
                    let players = if swapped {
                        [second, first]
                    } else {
                        [first, second]
                    };
                    let mut records = play(&engine, players, game / 2);
                    if swapped {
                        records.swap(0, 1);
                    }
                    let mut total = total.lock().unwrap();
                    for (sum, record) in total.iter_mut().zip(records) {
                        sum.wins += record.wins;
                        sum.draws += record.draws;
                        sum.points += record.points;
                        sum.bingos += record.bingos;
                        sum.moves += record.moves;
                        sum.time += record.time;
                        sum.slowest = sum.slowest.max(record.slowest);
                    }
                }
            });
        }
    });

    let count = games as f64;
    let total = total.into_inner().unwrap();
    for (name, record) in arguments[1..3].iter().zip(total) {
        let rate = (f64::from(record.wins) + f64::from(record.draws) / 2.0) / count;
        println!(
            "{name:>12}: {:5.1} % ± {:.1} | {:5.1} points | {:.2} bingos | {:8.2} ms a move, slowest {:.2} s",
            100.0 * rate,
            196.0 * (rate * (1.0 - rate) / count).sqrt(),
            record.points as f64 / count,
            f64::from(record.bingos) / count,
            1000.0 * record.time / f64::from(record.moves),
            record.slowest,
        );
    }
    Ok(())
}
