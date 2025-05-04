use core::f64;
use std::{
    cmp::Ordering,
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Write},
    time::Instant,
};

use crate::{
    board::{
        create_multiplier_board, BoardPosition, Direction, MultiplierBoard, ScrabbleBoard,
        GRID_SIZE,
    },
    char_utils::LETTER_VALUES,
    dictionary::Dictionary,
    gaddag::JokerPositions,
    Rack, ScrabblePlay,
};
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::collections::HashMap as StdHashMap;

pub enum MoveType {
    PlaceWord(ScrabblePlay),
    Exchange,
    Pass,
    GameOver,
}

#[derive(Clone, Debug)]
pub struct RackLeave {
    pub leave: HashMap<char, usize>,
    pub whos_turn: usize,
    pub which_turn: usize,
    pub curr_score: usize,
}

#[derive(Clone, Debug)]
pub struct RackLeaveInfo {
    pub leave: HashMap<char, usize>,
    pub times_seen: usize,
    pub total_average_score: usize,
}

pub struct GameState<'a> {
    pub dictionary: &'a Dictionary,
    pub current_board: ScrabbleBoard<'a>,
    pub racks: (Rack, Rack),
    pub scores: (usize, usize),
    pub turn: usize,
    pub letter_bag: Vec<char>,
    pub game_length: usize,
    pub rack_leaves: Vec<RackLeave>,
    pub rack_leaves_map: StdHashMap<String, (usize, usize)>,
}

impl<'a> GameState<'a> {
    pub fn new(
        dictionary: &'a Dictionary,
        current_board: ScrabbleBoard<'a>,
        racks: (Rack, Rack),
        scores: (usize, usize),
        turn: usize,
        rack_leaves_map: StdHashMap<String, (usize, usize)>,
    ) -> Self {
        let mut letter_bag = vec![
            'A', 'A', 'A', 'A', 'A', 'Á', 'Á', 'B', 'B', 'C', 'C', 'C', 'Č', 'D', 'D', 'D', 'Ď',
            'E', 'E', 'E', 'E', 'E', 'É', 'É', 'Ě', 'Ě', 'F', 'G', 'H', 'H', 'H', 'I', 'I', 'I',
            'I', 'Í', 'Í', 'Í', 'J', 'J', 'K', 'K', 'K', 'L', 'L', 'L', 'M', 'M', 'M', 'N', 'N',
            'N', 'N', 'N', 'Ň', 'O', 'O', 'O', 'O', 'O', 'O', 'Ó', 'P', 'P', 'P', 'R', 'R', 'R',
            'Ř', 'Ř', 'S', 'S', 'S', 'S', 'Š', 'Š', 'T', 'T', 'T', 'T', 'Ť', 'U', 'U', 'U', 'Ú',
            'Ů', 'V', 'V', 'V', 'V', 'X', 'Y', 'Y', 'Ý', 'Ý', 'Z', 'Z', 'Ž', '*', '*',
        ];

        let mut rng = thread_rng();
        letter_bag.shuffle(&mut rng);

        GameState {
            dictionary,
            current_board,
            racks,
            scores,
            turn,
            letter_bag,
            game_length: 0,
            rack_leaves: vec![],
            rack_leaves_map,
        }
    }
}

pub fn preprocess_rack_leaves(
    rack_leave_infos: &Vec<RackLeaveInfo>,
) -> StdHashMap<String, (usize, usize)> {
    let mut lookup_map = StdHashMap::with_capacity(rack_leave_infos.len());

    for info in rack_leave_infos {
        let key = rack_to_string(&info.leave);
        lookup_map.insert(key, (info.times_seen, info.total_average_score));
    }
    println!("Finished preprocessing rack leaves");

    lookup_map
}

// function to convert rack to string key
fn rack_to_string(rack: &HashMap<char, usize>) -> String {
    let mut chars: Vec<(char, usize)> = rack.iter().map(|(&k, &v)| (k, v)).collect();
    chars.sort_by_key(|&(k, _)| k);

    let mut result = String::with_capacity(chars.len() * 5);
    result.push('{');

    for (i, (ch, count)) in chars.iter().enumerate() {
        if i > 0 {
            result.push_str(", ");
        }
        result.push('\'');
        result.push(*ch);
        result.push('\'');
        result.push_str(": ");
        result.push_str(&count.to_string());
    }

    result.push('}');
    result
}

// function to convert rack dict to a string of chars
fn rack_to_char_string(rack: &HashMap<char, usize>) -> String {
    // for example {'A': 5, 'B': 2} -> AAAAABB
    let mut chars: Vec<(char, usize)> = rack.iter().map(|(&k, &v)| (k, v)).collect();
    chars.sort_by_key(|&(k, _)| k);

    let mut result = String::new();
    for (ch, count) in chars.iter() {
        for _ in 0..*count {
            result.push(*ch);
        }
    }
    result
}

pub fn init_game<'a>(
    dict: &'a Dictionary,
    multiplier_board: &'a MultiplierBoard,
    rack_leaves_map: &'a StdHashMap<String, (usize, usize)>,
) -> GameState<'a> {
    let board = ScrabbleBoard::new(dict, multiplier_board);
    let rack_1: Rack = HashMap::new();
    let rack_2: Rack = HashMap::new();

    let mut game_state = GameState::new(
        dict,
        board,
        (rack_1, rack_2),
        (0, 0),
        0,
        rack_leaves_map.clone(),
    );

    // generate racks for both players
    for _ in 0..7 {
        let letter = game_state.letter_bag.pop().unwrap();
        let mut rack = game_state.racks.0.clone();
        if let Some(count) = rack.get_mut(&letter) {
            *count += 1;
        } else {
            rack.insert(letter, 1);
        }

        game_state.racks.0 = rack;
    }
    for _ in 0..7 {
        let letter = game_state.letter_bag.pop().unwrap();
        let mut rack = game_state.racks.1.clone();
        if let Some(count) = rack.get_mut(&letter) {
            *count += 1;
        } else {
            rack.insert(letter, 1);
        }

        game_state.racks.1 = rack;
    }

    game_state
}

// Function works with GameState regardless of its lifetime parameter
pub fn play_move(game_info: &mut GameState<'_>, player_move: &ScrabblePlay, fill_rack: bool) {
    // get player's rack whose turn it is
    let player_rack = if game_info.turn == 0 {
        // print word and score and rack
        /* println!(
            "Player {} played word: {} with rack: {:?} for score: {}",
            game_info.turn + 1,
            player_move.word,
            game_info.racks.0,
            player_move.score
        ); */
        &mut game_info.racks.0
    } else {
        // print word and score and rack
        /* println!(
            "Player {} played word: {} with rack: {:?} for score: {}",
            game_info.turn + 1,
            player_move.word,
            game_info.racks.1,
            player_move.score
        ); */
        &mut game_info.racks.1
    };

    // extract board word from notation word
    // and remove letters from rack
    let mut word = String::new();
    let mut curr_pos = player_move.position;
    let mut skip_next = false;
    let mut used_tiles = 0;
    for letter in player_move.word.chars() {
        if letter == '(' {
            skip_next = true;
            continue;
        } else if letter == ')' {
            continue;
        }

        // check if letter was already placed
        if skip_next {
            skip_next = false;
            word.push('.');
            continue;
        } else {
            used_tiles += 1;
            word.push(letter);
        }
        // remove letter from rack
        let char_to_remove = if letter.is_lowercase() {
            '*' // Remove joker for lowercase letters
        } else {
            letter // Remove the actual letter for uppercase
        };

        if let Some(count) = player_rack.get_mut(&char_to_remove) {
            *count -= 1;
            if *count == 0 {
                player_rack.remove(&char_to_remove);
            }
        } else {
            panic!(
                "Letter {} not found in rack {:?}",
                char_to_remove, player_rack
            );
        }

        curr_pos.1 += 1;
    }

    let word_position = match player_move.direction {
        Direction::Horizontal => (player_move.position.0, player_move.position.1),
        Direction::Vertical => (player_move.position.1, player_move.position.0),
    };
    game_info
        .current_board
        .place_word(word_position, &word, player_move.direction)
        .unwrap();

    // add score
    if game_info.turn == 0 {
        game_info.scores.0 += player_move.score;
    } else {
        game_info.scores.1 += player_move.score;
    }

    let mut rack_leave: HashMap<char, usize> = HashMap::new();
    // add whole rack to rack leave
    for (letter, count) in player_rack.iter() {
        if let Some(rack_count) = rack_leave.get_mut(letter) {
            *rack_count += count;
        } else {
            rack_leave.insert(*letter, *count);
        }
    }

    // add to rack letters such that rack has 7 letters
    if !fill_rack {
        return;
    }

    for _ in 0..used_tiles {
        if game_info.letter_bag.len() == 0 {
            break;
        }
        let letter = game_info.letter_bag.pop().unwrap();
        if let Some(count) = player_rack.get_mut(&letter) {
            *count += 1;
        } else {
            player_rack.insert(letter, 1);
        }
    }
}

// this functions tries to find the rack leave in the rack_leaves.txt file
// and adjusts the score of the rack leave
fn static_analysis(game_info: &mut GameState<'_>, plays: &mut [ScrabblePlay]) {
    const MEDIAN_VALUE: f64 = 18.875;

    for play in plays.iter_mut() {
        let key = rack_to_string(&play.rack_leave);

        if let Some(&(times_seen, total_score)) = game_info.rack_leaves_map.get(&key) {
            let average_score = total_score as f64 / times_seen as f64;
            let diff = average_score - MEDIAN_VALUE;
            play.value += diff * 2.0; // favor good rack leaves more that bad rack leaves
        } else {
            // if rack leave is empty, don't add any points
            if play.rack_leave.is_empty() {
                continue;
            }

            let rack_string = rack_to_char_string(&play.rack_leave);

            // Joker should be only used for plays with high value
            if rack_string.contains('*') {
                play.value += 22.0;
            }

            // check vowels to consonants ratio
            let mut vowels = 0;
            let mut consonants = 0;

            let vowel_chars = [
                'A', 'Á', 'E', 'É', 'I', 'Í', 'O', 'Ó', 'U', 'Ú', 'Ů', 'Y', 'Ý',
            ];
            for letter in rack_string.chars() {
                if letter == '*' {
                    continue;
                }
                if vowel_chars.contains(&letter) {
                    vowels += 1;
                } else {
                    consonants += 1;
                }
            }

            if vowels == 0 && consonants == 0 {
                continue;
            }

            // ideal ratio is 40 % vowels to 60 % consonants
            // max added points for great vowel to constant ratio is 5
            // min added points for bad vowel to constant ratio is -5

            let ratio = (vowels as f64) / (consonants + vowels) as f64;

            let distance_from_ideal = ratio - 0.4;
            let adjustment = 5.0 * (1.0 - (distance_from_ideal * distance_from_ideal / 0.16));

            if !adjustment.is_nan() {
                play.value += adjustment;
            }
        }
    }
}

fn monte_carlo(
    game_info: &mut GameState<'_>,
    top_plays: &mut [ScrabblePlay],
    num_simulations: usize,
) -> ScrabblePlay {
    // Clone the original game state for restoration after simulations
    let original_turn = game_info.turn;
    let original_racks = game_info.racks.clone();
    let original_scores = game_info.scores;
    let original_board = game_info.current_board.clone();
    let original_letter_bag = game_info.letter_bag.clone();

    let mut n = 0;

    for play in top_plays.iter_mut() {
        let mut total_score_diff = 0.0;
        let mut simulations_completed = 0;
        n += 1;
        /* println!(
            "trying play #{}: {} with score {}",
            n, play.word, play.score
        ); */

        // Play the move once outside the simulation loop
        game_info.racks = original_racks.clone();
        game_info.scores = original_scores;
        game_info.turn = original_turn;
        game_info.current_board = original_board.clone();
        game_info.letter_bag = original_letter_bag.clone();

        // 1. Simulate playing this move
        play_move(game_info, play, false);

        // Save the post-play state
        let post_play_turn = game_info.turn;
        let post_play_racks = game_info.racks.clone();
        let post_play_scores = game_info.scores;
        let post_play_board = game_info.current_board.clone();
        let post_play_letter_bag = game_info.letter_bag.clone();

        // Use a single RNG instance
        use rand::seq::SliceRandom;
        use rand::thread_rng;
        let mut rng = thread_rng();

        for sim_num in 0..num_simulations {
            // Restore game state for this simulation
            game_info.racks = post_play_racks.clone();
            game_info.scores = post_play_scores;
            game_info.turn = post_play_turn;
            game_info.current_board = post_play_board.clone();
            game_info.letter_bag = post_play_letter_bag.clone();

            // Switch turn to opponent
            let opponent_turn = 1 - original_turn;
            game_info.turn = opponent_turn;

            // 2. Generate opponent's random rack
            // First, return opponent's tiles to letter bag
            let mut opponent_rack = if original_turn == 0 {
                game_info.racks.1.clone()
            } else {
                game_info.racks.0.clone()
            };

            for (ch, count) in opponent_rack.iter() {
                for _ in 0..*count {
                    game_info.letter_bag.push(*ch);
                }
            }

            // Clear opponent's rack
            if original_turn == 0 {
                game_info.racks.1.clear();
            } else {
                game_info.racks.0.clear();
            }

            // Shuffle letter bag
            game_info.letter_bag.shuffle(&mut rng);

            // Draw 7 random tiles for opponent (or as many as available)
            let mut opponent_rack = HashMap::new();
            let draw_count = std::cmp::min(7, game_info.letter_bag.len());
            for _ in 0..draw_count {
                let letter = game_info.letter_bag.pop().unwrap();

                if let Some(count) = opponent_rack.get_mut(&letter) {
                    *count += 1;
                } else {
                    opponent_rack.insert(letter, 1);
                }
            }

            if original_turn == 0 {
                game_info.racks.1 = opponent_rack.clone();
            } else {
                game_info.racks.0 = opponent_rack.clone();
            }

            // 3. Generate opponent's plays
            let mut opponent_plays = get_all_plays(game_info);
            static_analysis(game_info, &mut opponent_plays);

            // 4. Simulate opponent's best play if there are any
            if !opponent_plays.is_empty() {
                let best_opponent_play = opponent_plays
                    .iter()
                    .max_by(|a, b| a.score.cmp(&b.score))
                    .unwrap();
                play_move(game_info, &best_opponent_play, false);
            }

            // Switch turn back to original player
            game_info.turn = original_turn;

            // 5. Draw random tiles for us (or as many as available)
            let mut our_rack = if original_turn == 0 {
                game_info.racks.0.clone()
            } else {
                game_info.racks.1.clone()
            };

            // First, return our tiles to letter bag
            for (ch, count) in our_rack.iter() {
                for _ in 0..*count {
                    game_info.letter_bag.push(*ch);
                }
            }

            // Clear our rack
            if original_turn == 0 {
                game_info.racks.0.clear();
            } else {
                game_info.racks.1.clear();
            }

            // Shuffle letter bag
            game_info.letter_bag.shuffle(&mut rng);

            // Draw 7 random tiles for us (or as many as available)
            let mut draw_count = std::cmp::min(7, game_info.letter_bag.len());
            if draw_count > our_rack.len() {
                draw_count -= our_rack.len();
            } else {
                draw_count = 0;
            }
            for _ in 0..draw_count {
                let letter = game_info.letter_bag.pop().unwrap();

                if let Some(count) = our_rack.get_mut(&letter) {
                    *count += 1;
                } else {
                    our_rack.insert(letter, 1);
                }
            }

            if original_turn == 0 {
                game_info.racks.0 = our_rack.clone();
            } else {
                game_info.racks.1 = our_rack.clone();
            }

            // 6. Generate our follow-up plays
            let mut our_plays = get_all_plays(game_info);
            static_analysis(game_info, &mut our_plays);

            // 7. Simulate our best follow-up play if there are any
            if !our_plays.is_empty() {
                let best_our_play = our_plays
                    .iter()
                    .max_by(|a, b| a.score.cmp(&b.score))
                    .unwrap();
                play_move(game_info, &best_our_play, false);
            }

            // 8. Calculate score difference
            let our_final_score = if original_turn == 0 {
                game_info.scores.0
            } else {
                game_info.scores.1
            };

            let opponent_final_score = if original_turn == 0 {
                game_info.scores.1
            } else {
                game_info.scores.0
            };

            // The overall score differential
            let score_diff = our_final_score as isize - opponent_final_score as isize;
            total_score_diff += score_diff as f64;
            simulations_completed += 1;
        }

        // 9. Update play's value based on average score difference
        let avg_score_diff = total_score_diff / simulations_completed as f64;
        play.value = avg_score_diff;

        // println!("Play: {}, Score Diff: {}", play.word, avg_score_diff);
    }

    // Restore original game state
    game_info.racks = original_racks;
    game_info.scores = original_scores;
    game_info.turn = original_turn;
    game_info.current_board = original_board;
    game_info.letter_bag = original_letter_bag;

    // Re-sort plays by updated value
    top_plays.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap());

    /* println!("Top plays after Monte Carlo simulation:");
    for play in top_plays.iter() {
        println!("Play: {}, Value: {}", play.word, play.value);
    } */

    if top_plays.len() > 0 {
        return top_plays[0].clone();
    } else {
        return ScrabblePlay {
            word: "".to_string(),
            position: (0, 0),
            direction: Direction::Horizontal,
            joker_positions: vec![],
            score: 0,
            value: 0.0,
            rack_leave: HashMap::new(),
            bingo: false,
            player: game_info.turn,
        };
    }
}

fn minimax<'a, 'b>(
    game_state: &'a mut GameState<'b>,
    depth: usize,
    alpha: isize,
    beta: isize,
    maximizing_player: bool,
) -> (Option<ScrabblePlay>, isize) {
    // Base case: if we've reached maximum depth or the game is over
    if depth == 0 || game_state.racks.0.is_empty() || game_state.racks.1.is_empty() {
        return (None, evaluate_position(game_state));
    }

    // Determine whose turn it is for generating moves
    let original_turn = game_state.turn;
    game_state.turn = if maximizing_player { 0 } else { 1 };

    // Get all possible plays for the current player
    let plays = get_all_plays(game_state);

    // only take into account the first 5 plays
    let plays = if plays.len() > 5 {
        plays[0..5].to_vec()
    } else {
        plays
    };

    // Restore the original turn
    game_state.turn = original_turn;

    // If no plays are available, player must pass
    if plays.is_empty() {
        // Simulate pass and continue search with next player
        let mut next_game_state = clone_game_state(game_state);
        next_game_state.turn = 1 - next_game_state.turn;
        let (_, eval) = minimax(
            &mut next_game_state,
            depth - 1,
            alpha,
            beta,
            !maximizing_player,
        );
        return (None, eval);
    }

    if maximizing_player {
        let mut max_eval = isize::MIN;
        let mut best_move = None;

        for play in plays {
            // Create a new game state to simulate this move
            let mut next_game_state = clone_game_state(game_state);

            // Apply move and switch turns
            play_move(&mut next_game_state, &play, true);
            next_game_state.turn = 1 - next_game_state.turn;

            // Recursively evaluate the resulting position
            let (_, eval) = minimax(&mut next_game_state, depth - 1, alpha, beta, false);

            // Update best move if needed
            if eval > max_eval {
                max_eval = eval;
                best_move = Some(play.clone());
            }

            // Alpha-beta pruning
            let alpha = alpha.max(eval);
            if beta <= alpha {
                break; // Beta cutoff
            }
        }

        return (best_move, max_eval);
    } else {
        let mut min_eval = isize::MAX;
        let mut best_move = None;

        for play in plays {
            // Create a new game state to simulate this move
            let mut next_game_state = clone_game_state(game_state);

            // Apply move and switch turns
            play_move(&mut next_game_state, &play, true);
            next_game_state.turn = 1 - next_game_state.turn;

            // Recursively evaluate the resulting position
            let (_, eval) = minimax(&mut next_game_state, depth - 1, alpha, beta, true);

            // Update best move if needed
            if eval < min_eval {
                min_eval = eval;
                best_move = Some(play.clone());
            }

            // Alpha-beta pruning
            let beta = beta.min(eval);
            if beta <= alpha {
                break; // Alpha cutoff
            }
        }

        return (best_move, min_eval);
    }
}

// Evaluate the board position from Player 0's perspective
fn evaluate_position(game_state: &GameState) -> isize {
    // Basic score differential
    let score_diff = game_state.scores.0 as isize - game_state.scores.1 as isize;

    // If the game is over, add the remaining tile values
    if game_state.racks.0.is_empty() {
        // Player 0 has gone out, add the value of player 1's remaining tiles
        let rack_1_value = calculate_rack_value(&game_state.racks.1);
        return score_diff + rack_1_value;
    } else if game_state.racks.1.is_empty() {
        // Player 1 has gone out, subtract the value of player 0's remaining tiles
        let rack_0_value = calculate_rack_value(&game_state.racks.0);
        return score_diff - rack_0_value;
    }

    score_diff
}

// Calculate the point value of letters in a rack
fn calculate_rack_value(rack: &HashMap<char, usize>) -> isize {
    let mut value = 0;
    for (letter, count) in rack {
        if letter == &'*' {
            continue; // Skip jokers in valuation
        }

        let letter_value = LETTER_VALUES
            .iter()
            .find(|(ch, _)| *ch == letter.to_uppercase().next().unwrap())
            .map_or(0, |(_, v)| *v as isize);

        value += letter_value * (*count as isize);
    }
    value
}

// Create a clone of the game state for simulation
fn clone_game_state<'a, 'b>(game_state: &'a GameState<'b>) -> GameState<'b> {
    GameState {
        dictionary: game_state.dictionary,
        current_board: game_state.current_board.clone(), // This requires a Clone implementation
        racks: (game_state.racks.0.clone(), game_state.racks.1.clone()),
        scores: game_state.scores,
        turn: game_state.turn,
        letter_bag: game_state.letter_bag.clone(),
        rack_leaves: Vec::new(),
        game_length: game_state.game_length,
        rack_leaves_map: game_state.rack_leaves_map.clone(),
    }
}

pub fn get_all_plays<'a, 'b>(game_info: &'a mut GameState<'b>) -> Vec<ScrabblePlay> {
    let mut plays: Vec<ScrabblePlay> = vec![];
    let mut generated_words: Vec<(String, BoardPosition, JokerPositions)> = vec![];

    game_info.current_board.get_anchors();

    let rack = if game_info.turn == 0 {
        game_info.racks.0.clone()
    } else {
        game_info.racks.1.clone()
    };

    for row in 0..GRID_SIZE {
        generated_words.extend(game_info.dictionary.row_plays(
            &game_info.current_board,
            &rack,
            row,
        ));
    }

    for (word, pos, jokers) in generated_words.iter() {
        let score = game_info.current_board.calculate_score(
            pos,
            &word,
            Direction::Horizontal,
            jokers,
            true,
        );

        // notation word represents jokers as lowercase
        // and already placed tiles in ()
        let mut notation_word = String::new();
        let mut curr_pos = *pos;
        let mut rack_leave: HashMap<char, usize> = if game_info.turn == 0 {
            game_info.racks.0.clone()
        } else {
            game_info.racks.1.clone()
        };
        for letter in word.chars() {
            if letter.is_uppercase() {
                // check if joker
                if jokers.contains(&curr_pos) {
                    notation_word.push(letter.to_lowercase().next().unwrap());

                    if let Some(count) = rack_leave.get_mut(&'*') {
                        if *count > 1 {
                            *count -= 1;
                        } else {
                            *count = 0; // Set to zero temporarily
                        }
                    }

                    if rack_leave.get(&'*') == Some(&0) {
                        rack_leave.remove(&'*');
                    }
                } else {
                    notation_word.push(letter.to_uppercase().next().unwrap());

                    if let Some(count) = rack_leave.get_mut(&letter) {
                        if *count > 1 {
                            *count -= 1;
                        } else {
                            *count = 0; // Set to zero temporarily
                        }
                    }

                    if rack_leave.get(&letter) == Some(&0) {
                        rack_leave.remove(&letter);
                    }
                }
            } else if letter.is_lowercase() {
                notation_word.push('(');
                // check if joker
                if jokers.contains(&curr_pos) {
                    notation_word.push(letter.to_lowercase().next().unwrap());
                } else {
                    notation_word.push(letter.to_uppercase().next().unwrap());
                }
                notation_word.push(')');
            }

            curr_pos.1 += 1;
        }

        let play = ScrabblePlay {
            word: notation_word,
            position: *pos,
            direction: Direction::Horizontal,
            joker_positions: jokers.to_vec(),
            score: score.0,
            value: score.0 as f64,
            rack_leave: rack_leave,
            bingo: score.1,
            player: game_info.turn,
        };
        plays.push(play);
    }

    let mut generated_words: Vec<(String, BoardPosition, JokerPositions)> = vec![];
    game_info.current_board = game_info.current_board.transpose();
    game_info.current_board.get_anchors();

    for col in 0..GRID_SIZE {
        generated_words.extend(game_info.dictionary.row_plays(
            &game_info.current_board,
            &rack,
            col,
        ));
    }

    for (word, pos, jokers) in generated_words.iter() {
        let score = game_info.current_board.calculate_score(
            pos,
            &word,
            Direction::Horizontal,
            jokers,
            true,
        );

        // notation word represents jokers as lowercase
        // and already placed tiles in ()
        let mut notation_word = String::new();
        let mut curr_pos = *pos;
        let mut rack_leave: HashMap<char, usize> = if game_info.turn == 0 {
            game_info.racks.0.clone()
        } else {
            game_info.racks.1.clone()
        };
        for letter in word.chars() {
            if letter.is_uppercase() {
                // check if joker
                if jokers.contains(&curr_pos) {
                    notation_word.push(letter.to_lowercase().next().unwrap());

                    if let Some(count) = rack_leave.get_mut(&'*') {
                        if *count > 1 {
                            *count -= 1;
                        } else {
                            *count = 0; // Set to zero temporarily
                        }
                    }

                    if rack_leave.get(&'*') == Some(&0) {
                        rack_leave.remove(&'*');
                    }
                } else {
                    notation_word.push(letter.to_uppercase().next().unwrap());

                    if let Some(count) = rack_leave.get_mut(&letter) {
                        if *count > 1 {
                            *count -= 1;
                        } else {
                            *count = 0; // Set to zero temporarily
                        }
                    }

                    if rack_leave.get(&letter) == Some(&0) {
                        rack_leave.remove(&letter);
                    }
                }
            } else if letter.is_lowercase() {
                notation_word.push('(');
                // check if joker
                if jokers.contains(&curr_pos) {
                    notation_word.push(letter.to_lowercase().next().unwrap());
                } else {
                    notation_word.push(letter.to_uppercase().next().unwrap());
                }
                notation_word.push(')');
            }

            curr_pos.1 += 1;
        }

        let play = ScrabblePlay {
            word: notation_word,
            position: *pos,
            direction: Direction::Vertical,
            joker_positions: jokers.to_vec(),
            score: score.0,
            value: score.0 as f64,
            rack_leave: rack_leave,
            bingo: score.1,
            player: game_info.turn,
        };
        plays.push(play);
    }

    // transpose board back
    game_info.current_board = game_info.current_board.transpose();

    return plays;
}

fn count_total_tiles(rack1: &HashMap<char, usize>, rack2: &HashMap<char, usize>) -> usize {
    let mut count = 0;
    for (_, num) in rack1.iter() {
        count += num;
    }
    for (_, num) in rack2.iter() {
        count += num;
    }
    count
}

// Function works with GameState regardless of its lifetime parameter
pub fn play_best_play<'a, 'b>(
    game_info: &'a mut GameState<'b>,
    p1_local_max_move: &mut usize,
) -> MoveType {
    if game_info.letter_bag.is_empty() && game_info.turn == 0 {
        // Set depth based on remaining tiles (deeper search for fewer tiles)
        let total_tiles_remaining = count_total_tiles(&game_info.racks.0, &game_info.racks.1);
        let depth = if total_tiles_remaining <= 7 {
            total_tiles_remaining + 1 // Search to end of game
        } else {
            7 // Default search depth for larger positions
        };

        println!("Calling minimax with depth {}", depth);
        // Use minimax to find best move
        let (best_move_option, eval) = minimax(
            game_info,
            depth,
            isize::MIN,
            isize::MAX,
            game_info.turn == 0,
        );

        // get all moves here
        let all_moves = get_all_plays(game_info);

        if let Some(best_play) = best_move_option {
            // check if most scoring move is the same as best play
            println!("Best move score: {:?}", all_moves[0]);
            println!("Best play: {:?}", best_play);

            play_move(game_info, &best_play, true);

            // Check if game is over
            if game_info.racks.0.is_empty() || game_info.racks.1.is_empty() {
                let (current_player_score, other_player_score) = match game_info.turn {
                    0 => (&mut game_info.scores.0, &mut game_info.scores.1),
                    _ => (&mut game_info.scores.1, &mut game_info.scores.0),
                };

                let opponent_rack = if game_info.turn == 0 {
                    &game_info.racks.1
                } else {
                    &game_info.racks.0
                };

                for (letter, count) in opponent_rack.iter() {
                    if letter == &'*' {
                        continue;
                    }
                    let value = LETTER_VALUES
                        .iter()
                        .find(|(ch, _)| *ch == letter.to_uppercase().next().unwrap())
                        .map_or(0, |(_, value)| *value as usize * count);

                    *current_player_score += value;

                    *other_player_score = if *other_player_score > value {
                        *other_player_score - value
                    } else {
                        0 // Avoid negative scores
                    };
                }

                return MoveType::GameOver;
            }

            // Change turn
            game_info.turn = 1 - game_info.turn;
            return MoveType::PlaceWord(best_play);
        } else {
            // No valid moves, pass
            game_info.turn = 1 - game_info.turn;
            return MoveType::Pass;
        }
    } else {
        let mut plays = get_all_plays(game_info);

        static_analysis(game_info, &mut plays);

        let mut top_plays = Vec::new();

        // sort plays by value
        /* plays.sort_by(|a, b| {
            b.value
                .partial_cmp(&a.value)
                // if a.value is NaN, b is bigger
                // if b.value is Nan, a is bigger
                .unwrap_or_else(|| a.value.partial_cmp(&b.value).unwrap())
        }); */

        plays.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap());

        // in the first move of the game, many of the plays are the same, only the position is different
        // so we need to filter them out to save time
        /* if game_info.game_length == 0 {
                   let mut top_plays_count = 0;
                   let mut index = 0;

                   loop {
                       if index >= plays.len() || top_plays_count >= 1 {
                           break;
                       }

                       // only consider plays that are Horizontal and the col is <= 7
                       if plays[index].direction == Direction::Horizontal && plays[index].position.1 <= 7 {
                           top_plays.push(plays[index].clone());
                           top_plays_count += 1;
                       }

                       index += 1;
                   }
               } else {
                   for i in 0..1 {
                       if i >= plays.len() {
                           break;
                       }
                       top_plays.push(plays[i].clone());
                   }
               }
        */

        // clone best play
        if plays.len() > 0 {
            if plays[0].score == 0 {
                return MoveType::Pass;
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
            if plays.len() > 5 {
                top_plays.push(plays[5].clone());
            }
            if plays.len() > 6 {
                top_plays.push(plays[6].clone());
            }
            if plays.len() > 7 {
                top_plays.push(plays[7].clone());
            }
            if plays.len() > 8 {
                top_plays.push(plays[8].clone());
            }
            if plays.len() > 9 {
                top_plays.push(plays[9].clone());
            }

            let best_play = if game_info.turn == 0 {
                let top_play = monte_carlo(game_info, &mut top_plays, 300);

                if top_play.score == 0 {
                    return MoveType::Pass;
                }
                /* println!(
                    "Player 1 played word {} with score: {}, the scores: {:?}",
                    top_play.word, top_play.score, game_info.scores
                ); */

                let score_play = plays
                    .iter()
                    .max_by(|a, b| a.score.cmp(&b.score))
                    .unwrap()
                    .clone();

                if top_play.word != score_play.word {
                    println!("top_play vs score_play: {:?} vs {:?}", top_play, score_play);
                }

                top_play
            } else {
                let play = plays
                    .iter()
                    .max_by(|a, b| a.score.cmp(&b.score))
                    .unwrap()
                    .clone();
                /* println!(
                    "Player 2 played word {} with score: {}, the scores: {:?}",
                    play.word, play.score, game_info.scores
                ); */

                play
            };

            if game_info.turn == 0 {
                let best_score_play = plays
                    .iter()
                    .max_by(|a, b| a.score.cmp(&b.score))
                    .unwrap()
                    .clone();

                if best_play.word == best_score_play.word {
                    *p1_local_max_move += 1;
                }
            }

            play_move(game_info, &best_play, true);

            // if player used all letters, game ends and they get all points from opponent's rack
            if game_info.racks.0.len() == 0 || game_info.racks.1.len() == 0 {
                let (current_player_score, other_player_score) = match game_info.turn {
                    0 => (&mut game_info.scores.0, &mut game_info.scores.1),
                    _ => (&mut game_info.scores.1, &mut game_info.scores.0),
                };

                let opponent_rack = if game_info.turn == 0 {
                    &game_info.racks.1
                } else {
                    &game_info.racks.0
                };

                for (letter, count) in opponent_rack.iter() {
                    if letter == &'*' {
                        continue;
                    }
                    // use LETTER_VALUES
                    let value = LETTER_VALUES
                        .iter()
                        .find(|(ch, _)| *ch == letter.to_uppercase().next().unwrap())
                        .map_or(0, |(_, value)| *value as usize * count);

                    *current_player_score += value;
                    *other_player_score -= value;
                }

                return MoveType::GameOver;
            }

            // change turn
            if game_info.turn == 0 {
                game_info.turn = 1;
            } else {
                game_info.turn = 0;
            }

            MoveType::PlaceWord(best_play)
        } else {
            if game_info.letter_bag.len() > 7 {
                let player_rack = if game_info.turn == 0 {
                    &mut game_info.racks.0
                } else {
                    &mut game_info.racks.1
                };
                let mut letters_to_remove = Vec::new();

                // find which letters to exchange
                for (letter, count) in player_rack.iter() {
                    for _ in 0..*count {
                        letters_to_remove.push(*letter);
                    }
                }

                // exchange letters in rack
                for letter in &letters_to_remove {
                    player_rack.remove(letter);

                    let new_letter = game_info.letter_bag.pop().unwrap();
                    if let Some(count) = player_rack.get_mut(&new_letter) {
                        *count += 1;
                    } else {
                        player_rack.insert(new_letter, 1);
                    }
                }

                // add letters to letter bag
                for letter in letters_to_remove {
                    game_info.letter_bag.push(letter);
                }

                // shuffle the letter bag
                let mut rng = thread_rng();
                game_info.letter_bag.shuffle(&mut rng);

                // change turns
                if game_info.turn == 0 {
                    game_info.turn = 1;
                } else {
                    game_info.turn = 0;
                }

                return MoveType::Exchange;
            }

            // change turns
            if game_info.turn == 0 {
                game_info.turn = 1;
            } else {
                game_info.turn = 0;
            }

            return MoveType::Pass;
        }
    }
}

pub fn load_rack_leaves() -> Vec<RackLeaveInfo> {
    // load rack_leaves from file "rack_leaves.txt"
    let mut rack_leave_infos: Vec<RackLeaveInfo> = vec![];
    let file = File::open("rack_leaves.txt").unwrap();
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line.unwrap();
        let parts: Vec<&str> = line.split(';').collect();
        if parts.len() != 3 {
            continue;
        }

        // Parse the leave string manually instead of using serde_json
        let leave_str = parts[0];
        let mut leave = HashMap::new();

        // Extract key-value pairs from the string like {'L': 1, 'Á': 1}
        // First, trim the curly braces
        let leave_str_trimmed = leave_str.trim_matches(|c| c == '{' || c == '}');

        // Split by comma and space to get key-value pairs
        for pair in leave_str_trimmed.split(", ") {
            // Split each pair by colon
            let kv: Vec<&str> = pair.split(':').collect();

            if kv.len() == 2 {
                // Extract the character from between single quotes
                let key_str = kv[0].trim().trim_matches('\'');
                if let Some(ch) = key_str.chars().next() {
                    // Parse the number
                    if let Ok(count) = kv[1].trim().parse::<usize>() {
                        leave.insert(ch, count);
                    }
                }
            }
        }

        let times_seen: usize = parts[1].parse().unwrap();
        let total_average_score: usize = parts[2].parse().unwrap();

        rack_leave_infos.push(RackLeaveInfo {
            leave,
            times_seen,
            total_average_score,
        });
    }

    rack_leave_infos.sort_by(|a, b| {
        let a_score = a.total_average_score / a.times_seen;
        let b_score = b.total_average_score / b.times_seen;
        b_score.cmp(&a_score)
    });

    return rack_leave_infos;
}

pub fn simulate(dict: &Dictionary, num_of_games: usize) {
    let multiplier_board = create_multiplier_board();
    let rack_leave_infos = load_rack_leaves();
    let rack_leaves_map = preprocess_rack_leaves(&rack_leave_infos);

    let mut pass_count = 0;

    let mut p1_wins = 0;
    let mut p2_wins = 0;
    let mut draws = 0;
    let mut total_p1_score = 0;
    let mut total_p2_score = 0;
    let mut game_lengths = 0;
    let mut p1_turns = 0;
    let mut p2_turns = 0;
    let mut p1_bingos = 0;
    let mut p2_bingos = 0;
    let mut p1_local_max_move = 0;
    let mut p2_local_max_move = 0;
    let mut p1_time_per_move = 0.0;
    let mut p2_time_per_move = 0.0;

    let mut starting_player = 0;

    // simulate 100 games
    for n in 0..num_of_games {
        let mut game_state: GameState = init_game(&dict, &multiplier_board, &rack_leaves_map);
        game_state.turn = starting_player;
        starting_player = 1 - starting_player; // alternate starting player

        let mut curr_game_length = 0;
        loop {
            if game_state.turn == 0 {
                p1_turns += 1;
            } else {
                p2_turns += 1;
            }

            curr_game_length += 1;

            // time this function
            let start_time = Instant::now();
            let result = play_best_play(&mut game_state, &mut p1_local_max_move);
            let elapsed_time = start_time.elapsed().as_secs_f64();
            if game_state.turn == 0 {
                p2_time_per_move += elapsed_time;
            } else {
                p1_time_per_move += elapsed_time;
            }

            let mut game_over = false;

            match result {
                MoveType::PlaceWord(play) => {
                    pass_count = 0;
                    if play.bingo {
                        if play.player == 0 {
                            p1_bingos += 1;
                        } else {
                            p2_bingos += 1;
                        }
                    }
                }
                MoveType::Exchange => {
                    pass_count += 1;
                }
                MoveType::Pass => {
                    pass_count += 1;
                }
                MoveType::GameOver => {
                    game_over = true;
                }
            }
            if pass_count >= 3 || game_over {
                println!("GAME {} OVER, scores: {:?}", n + 1, game_state.scores);
                /* println!("Player 1 score: {}", game_state.scores.0);
                println!("Player 2 score: {}", game_state.scores.1);
                println!("Player 1 rack: {:?}", game_state.racks.0);
                println!("Player 2 rack: {:?}", game_state.racks.1);
                println!("Letter bag: {:?}", game_state.letter_bag); */

                total_p1_score += game_state.scores.0;
                total_p2_score += game_state.scores.1;
                if game_state.scores.0 > game_state.scores.1 {
                    p1_wins += 1;
                } else if game_state.scores.1 > game_state.scores.0 {
                    p2_wins += 1;
                } else {
                    draws += 1;
                }
                break;
            }
        }

        game_lengths += curr_game_length;
    }
    /*
       Print:
           win/draw/lose
           average score/game
           tahy/hru
           bingo/hru
           skore/tah
           čas/tah
           % lokálně maximální skóre
    */
    println!("------------------------------------------");
    println!("Player 1 wins: {}", p1_wins);
    println!("Player 2 wins: {}", p2_wins);
    println!("Draws: {}", draws);
    println!(
        "Average Player 1 score: {}",
        total_p1_score as f64 / num_of_games as f64
    );
    println!(
        "Average Player 2 score: {}",
        total_p2_score as f64 / num_of_games as f64
    );
    println!(
        "Average Player 1 score per turn: {}",
        total_p1_score as f64 / p1_turns as f64
    );
    println!(
        "Average Player 2 score per turn: {}",
        total_p2_score as f64 / p2_turns as f64
    );
    println!(
        "Average Player 1 turns: {}",
        p1_turns as f64 / num_of_games as f64
    );
    println!(
        "Average Player 2 turns: {}",
        p2_turns as f64 / num_of_games as f64
    );
    println!(
        "Average Player 1 time per move: {}",
        p1_time_per_move / p1_turns as f64
    );
    println!(
        "Average Player 2 time per move: {}",
        p2_time_per_move / p2_turns as f64
    );
    println!(
        "Player 1 bingos: {}",
        p1_bingos as f64 / num_of_games as f64
    );
    println!(
        "Player 2 bingos: {}",
        p2_bingos as f64 / num_of_games as f64
    );
    println!(
        "Player 1 local max move: {}",
        p1_local_max_move as f64 / p1_turns as f64
    );
    println!(
        "Player 2 local max move: {}",
        p2_local_max_move / num_of_games
    );
    println!("Average game length: {}", game_lengths / num_of_games);
}
