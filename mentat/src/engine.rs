/*
 * Mentat - A Scrabble AI
 * Created as a part of Bachelor's thesis at VUT Brno
 * Author: Michal Pavlíček xpavlim00
 * Description: Entry point of the engine. Loads the data and picks the strategy for a position.
 */

use std::collections::HashMap;
use std::io;
use std::path::Path;

use crate::board::{create_multiplier_board, MultiplierBoard, ScrabbleBoard, GRID_SIZE};
use crate::dictionary::Dictionary;
use crate::simulation::{
    count_total_tiles, get_all_plays, load_rack_leaves, minimax, monte_carlo,
    preprocess_rack_leaves, static_analysis, GameState,
};
use crate::{load_dictionary, ScrabblePlay};

/// How much effort the engine puts into choosing a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    /// The highest scoring move.
    Greedy,
    /// Score adjusted by the value of the letters left on the rack.
    Static,
    /// Monte Carlo simulations, alpha-beta once the bag is empty.
    Deep,
}

/// A position to analyse, seen by the player on turn.
pub struct Position {
    /// Letters on the board: '.' is an empty square, a lowercase letter is a joker.
    pub board: [[char; GRID_SIZE]; GRID_SIZE],
    /// Letters on the rack, '*' is a joker.
    pub rack: String,
    /// Letters in the bag.
    pub letter_bag: String,
}

/// The loaded dictionary and rack statistics. Loading is slow and memory hungry, so share one.
pub struct Engine {
    dictionary: Dictionary,
    multipliers: MultiplierBoard,
    rack_leaves: HashMap<String, (usize, usize)>,
}

impl Engine {
    pub fn load(dictionary: &Path, rack_leaves: &Path) -> io::Result<Self> {
        Ok(Engine {
            dictionary: load_dictionary(dictionary)?,
            multipliers: create_multiplier_board(),
            rack_leaves: preprocess_rack_leaves(&load_rack_leaves(rack_leaves)?),
        })
    }

    /// Creates an engine from a word list, without rack statistics.
    pub fn from_words<'a>(words: impl IntoIterator<Item = &'a str>) -> Self {
        let mut dictionary = Dictionary::gaddag();
        for word in words {
            dictionary.insert(&word.to_uppercase());
        }
        Engine {
            dictionary,
            multipliers: create_multiplier_board(),
            rack_leaves: HashMap::new(),
        }
    }

    pub fn contains(&self, word: &str) -> bool {
        self.dictionary.contains(&word.to_uppercase())
    }

    /// Returns at most `limit` moves, the best one first.
    pub fn find_moves(
        &self,
        position: &Position,
        strategy: Strategy,
        limit: usize,
    ) -> Vec<ScrabblePlay> {
        let mut board = ScrabbleBoard::new(&self.dictionary, &self.multipliers);
        for (row, line) in position.board.iter().enumerate() {
            for (col, &letter) in line.iter().enumerate() {
                if letter != '.' {
                    board.place_tile((row, col), letter).unwrap();
                }
            }
        }

        let mut rack: HashMap<char, usize> = HashMap::new();
        for letter in position.rack.chars() {
            *rack.entry(letter).or_insert(0) += 1;
        }

        let mut game = GameState::new(
            &self.dictionary,
            board,
            (rack.clone(), rack),
            (0, 0),
            0,
            self.rack_leaves.clone(),
        );
        game.letter_bag = position.letter_bag.chars().collect();

        let mut plays = get_all_plays(&mut game);

        match strategy {
            Strategy::Greedy => plays.sort_by(|a, b| b.score.cmp(&a.score)),
            Strategy::Static => {
                static_analysis(&mut game, &mut plays);
                plays.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap());
            }
            Strategy::Deep if game.letter_bag.is_empty() => {
                let mut moves = alpha_beta_analysis(&mut game);
                moves.sort_by(|a, b| b.1.cmp(&a.1));
                plays = moves
                    .into_iter()
                    .map(|(mut play, value)| {
                        play.value = -1.0; // signals alpha-beta instead of Monte Carlo
                        play.monte_carlo_value = value as f64;
                        play
                    })
                    .collect();
            }
            Strategy::Deep => {
                static_analysis(&mut game, &mut plays);
                monte_carlo_analysis(&mut game, &mut plays);
                // simulated moves first, the rest by their static value
                plays.sort_by(|a, b| {
                    match (a.monte_carlo_value != 0.0, b.monte_carlo_value != 0.0) {
                        (true, true) => b
                            .monte_carlo_value
                            .partial_cmp(&a.monte_carlo_value)
                            .unwrap(),
                        (true, false) => std::cmp::Ordering::Less,
                        (false, true) => std::cmp::Ordering::Greater,
                        (false, false) => b.value.partial_cmp(&a.value).unwrap(),
                    }
                });
            }
        }

        plays.truncate(limit);
        plays
    }
}

/**
 * Function to analyze the game state and find the best moves.
 * @param game_info: The current game state.
 * @param plays: The list of all possible plays.
 *
 * For simplicity and time matters only takes into consideration 3 moves and does 250 simulations per move
 */
fn monte_carlo_analysis(game_info: &mut GameState, plays: &mut Vec<ScrabblePlay>) {
    let mut top_plays = Vec::new();

    plays.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap());
    // plays.sort_by(|a, b| b.score.cmp(&a.score));

    // clone best play
    if plays.len() > 0 {
        if plays[0].score == 0 {
            return;
        }
        top_plays.push(plays[0].clone());
        if plays.len() > 1 {
            top_plays.push(plays[1].clone());
        }
        if plays.len() > 2 {
            top_plays.push(plays[2].clone());
        }
        if plays.len() > 3 {
            top_plays.push(plays[3].clone());
        }
        if plays.len() > 4 {
            top_plays.push(plays[4].clone());
        }
        // remove those plays from plays
        for i in 0..5 {
            if plays.len() > i {
                plays.remove(0);
            }
        }

        let _top_play = monte_carlo(game_info, &mut top_plays, 250);

        // add each top_play to the beginning of plays
        for play in &top_plays {
            // check if play is already in plays
            plays.insert(0, play.clone());
        }
    }
}

fn alpha_beta_analysis(game_info: &mut GameState) -> Vec<(ScrabblePlay, isize)> {
    // Set depth based on remaining tiles (deeper search for fewer tiles)
    let total_tiles_remaining = count_total_tiles(&game_info.racks.0, &game_info.racks.1);
    let depth = if total_tiles_remaining <= 7 {
        total_tiles_remaining + 1 // Search to end of game
    } else {
        7 // Default search depth for larger positions
    };

    // Use minimax to find best move
    let mut minimax_moves = vec![];
    minimax(
        game_info,
        depth,
        isize::MIN,
        isize::MAX,
        game_info.turn == 0,
        true,
        &mut minimax_moves,
    );

    minimax_moves
}
