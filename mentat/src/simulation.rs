use std::{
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
use serde_json::json;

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
    pub rack_leaves: Vec<RackLeave>,
}

impl<'a> GameState<'a> {
    pub fn new(
        dictionary: &'a Dictionary,
        current_board: ScrabbleBoard<'a>,
        racks: (Rack, Rack),
        scores: (usize, usize),
        turn: usize,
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
            rack_leaves: vec![],
        }
    }
}

pub fn init_game<'a>(dict: &'a Dictionary, multiplier_board: &'a MultiplierBoard) -> GameState<'a> {
    let board = ScrabbleBoard::new(dict, multiplier_board);
    let rack_1: Rack = HashMap::new();
    let rack_2: Rack = HashMap::new();

    let mut game_state = GameState::new(dict, board, (rack_1, rack_2), (0, 0), 0);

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
pub fn play_move(game_info: &mut GameState<'_>, player_move: &ScrabblePlay) {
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
            play_move(&mut next_game_state, &play);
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
            play_move(&mut next_game_state, &play);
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
    }
}

fn get_all_plays<'a, 'b>(game_info: &'a mut GameState<'b>) -> Vec<ScrabblePlay> {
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
        for letter in word.chars() {
            if letter.is_uppercase() {
                // check if joker
                if jokers.contains(&curr_pos) {
                    notation_word.push(letter.to_lowercase().next().unwrap());
                } else {
                    notation_word.push(letter.to_uppercase().next().unwrap());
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
            score,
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
        for letter in word.chars() {
            if letter.is_uppercase() {
                // check if joker
                if jokers.contains(&curr_pos) {
                    notation_word.push(letter.to_lowercase().next().unwrap());
                } else {
                    notation_word.push(letter.to_uppercase().next().unwrap());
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
            score,
        };
        plays.push(play);
    }

    // transpose board back
    game_info.current_board = game_info.current_board.transpose();

    // sort by play.
    plays.sort_by(|a, b| b.score.cmp(&a.score));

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
pub fn play_best_play<'a, 'b>(game_info: &'a mut GameState<'b>) -> MoveType {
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

            play_move(game_info, &best_play);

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
        let plays = get_all_plays(game_info);

        // clone best play
        if plays.len() > 0 {
            let best_play = plays[0].clone();
            play_move(game_info, &best_play);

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
                // TODO: For now exchanges all letters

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

pub fn simulate(dict: &Dictionary, num_of_games: usize) {
    let multiplier_board = create_multiplier_board();

    let mut pass_count = 0;
    let mut p1_wins = 0;
    let mut p2_wins = 0;
    let mut draws = 0;
    let mut total_p1_score = 0;
    let mut total_p2_score = 0;

    for n in 0..num_of_games {
        println!("Game: {}", n + 1);
        let mut game_state: GameState = init_game(&dict, &multiplier_board);
        loop {
            let result = play_best_play(&mut game_state);

            let mut game_over = false;

            match result {
                MoveType::PlaceWord(word) => {
                    // println!("Player {} played a word", game_state.turn + 1);
                    pass_count = 0;
                }
                MoveType::Exchange => {
                    // println!("Player {} exchanged letters", game_state.turn + 1);
                    pass_count = 0;
                }
                MoveType::Pass => {
                    // println!("Player {} passed", game_state.turn + 1);
                    pass_count += 1;
                }
                MoveType::GameOver => {
                    game_over = true;
                }
            }
            if pass_count >= 2 || game_over {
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
    }
    println!("------------------------------------------");
    println!("Player 1 wins: {}", p1_wins);
    println!("Player 2 wins: {}", p2_wins);
    println!("Draws: {}", draws);
    println!("Average Player 1 score: {}", total_p1_score / num_of_games);
    println!("Average Player 2 score: {}", total_p2_score / num_of_games);
}

pub fn endgame_experiment(dict: &Dictionary, num_of_games: usize) {
    let multiplier_board = create_multiplier_board();

    let mut p1_solver_wins = 0;
    let mut no_solver_wins = 0;
    let mut equal_outcomes = 0;

    // Additional statistics
    let mut solver_starting_games = 0;
    let mut solver_starting_wins = 0;
    let mut solver_not_starting_games = 0;
    let mut solver_not_starting_wins = 0;

    // For comparing with greedy approach
    let mut greedy_vs_solver_games = 0;
    let mut greedy_wins = 0;
    let mut solver_wins = 0;
    let mut greedy_solver_ties = 0;

    // Track score differences
    let mut total_solver_score_diff = 0;
    let mut total_regular_score_diff = 0;
    let mut max_solver_improvement = 0;
    let mut max_solver_worsening = 0;

    // Track game length stats
    let mut total_moves_with_solver = 0;
    let mut total_moves_without_solver = 0;
    let mut max_moves_with_solver = 0;
    let mut max_moves_without_solver = 0;

    // Track endgame results, e.g. if player1 won
    let mut p1_wins_solver = 0;
    let mut p1_wins_no_solver = 0;
    let mut p2_wins = 0;

    let mut thinking_time_total = 0.0;
    let mut moves_total = 0;

    for n in 0..num_of_games {
        println!("Game {}/{}", n + 1, num_of_games);

        // Step 1: Play game until letter bag is empty
        let mut original_game_state: GameState = init_game(dict, &multiplier_board);

        let mut pass_count = 0;
        // Play until the letter bag is empty
        while !original_game_state.letter_bag.is_empty() {
            let result = play_best_play(&mut original_game_state);

            match result {
                MoveType::GameOver => {
                    // If game ends before bag is empty, skip this game
                    println!("Game ended before bag was empty, skipping...");
                    continue;
                }
                MoveType::PlaceWord(_) => {
                    pass_count = 0;
                }
                MoveType::Exchange => {
                    pass_count += 1;
                }
                MoveType::Pass => {
                    pass_count += 1;
                }
            }

            if pass_count >= 3 {
                println!("Both players passed, ending game...");
                continue;
            }
        }

        println!("Letter bag empty! Starting endgame experiment...");

        // Step 2: Save the game state when letter bag is empty
        let base_game_state = clone_game_state(&original_game_state);

        // Step 3: Create three copies of the game state for our scenarios
        let mut game_with_solver = clone_game_state(&base_game_state);
        let mut game_without_solver = clone_game_state(&base_game_state);

        // Reset scores for clear comparison
        game_with_solver.scores = (0, 0);
        game_without_solver.scores = (0, 0);

        game_with_solver.turn = original_game_state.turn;
        game_without_solver.turn = original_game_state.turn;

        // Track if solver is starting player in this endgame
        let solver_is_starting = game_with_solver.turn == 0;
        if solver_is_starting {
            solver_starting_games += 1;
        } else {
            solver_not_starting_games += 1;
        }

        // Step 4: Play through endgame with solver for player 1
        println!("Playing endgame with solver for player 1...");
        // time the thinking
        let start_time = Instant::now();
        let moves_made = play_endgame_with_solver(&mut game_with_solver);
        let elapsed_time = start_time.elapsed().as_secs_f64();
        thinking_time_total += elapsed_time;
        moves_total += moves_made as usize;

        // Count moves made with solver
        let moves_with_solver = moves_made;
        total_moves_with_solver += moves_with_solver;
        max_moves_with_solver = max_moves_with_solver.max(moves_with_solver);

        // Step 5: Play through endgame without solver for either player
        println!("Playing endgame without solver...");
        let moves_made = play_endgame_without_solver(&mut game_without_solver);

        // Count moves made without solver
        let moves_without_solver = moves_made;
        total_moves_without_solver += moves_without_solver;
        max_moves_without_solver = max_moves_without_solver.max(moves_without_solver);

        // Step 7: Compare results
        println!(
            "Endgame with solver - P1: {}, P2: {}",
            game_with_solver.scores.0, game_with_solver.scores.1
        );
        println!(
            "Endgame without solver - P1: {}, P2: {}",
            game_without_solver.scores.0, game_without_solver.scores.1
        );

        if game_with_solver.scores.0 > game_with_solver.scores.1 {
            p1_wins_solver += 1;
        }
        if game_without_solver.scores.0 > game_without_solver.scores.1 {
            p1_wins_no_solver += 1;
        }

        // Compare final score differences
        let with_solver_diff =
            game_with_solver.scores.0 as isize - game_with_solver.scores.1 as isize;
        let without_solver_diff =
            game_without_solver.scores.0 as isize - game_without_solver.scores.1 as isize;

        // Update score difference stats
        total_solver_score_diff += with_solver_diff;
        total_regular_score_diff += without_solver_diff;

        // Track maximum improvements or worsening
        let improvement = with_solver_diff - without_solver_diff;
        if improvement > 0 {
            max_solver_improvement = max_solver_improvement.max(improvement);
        } else if improvement < 0 {
            max_solver_worsening = max_solver_worsening.min(improvement);
        }

        if with_solver_diff > without_solver_diff {
            println!("Solver improved outcome for player 1!");
            p1_solver_wins += 1;

            // Track if solver was starting player when it won
            if solver_is_starting {
                solver_starting_wins += 1;
            } else {
                solver_not_starting_wins += 1;
            }
        } else if with_solver_diff < without_solver_diff {
            println!("Solver worsened outcome for player 1!");
            no_solver_wins += 1;
        } else {
            println!("Solver made no difference.");
            equal_outcomes += 1;
        }

        println!("---------------------------------------------");
    }

    // Print summary statistics
    println!("EXPERIMENT RESULTS:");
    println!("Total games: {}", num_of_games);
    println!(
        "Games where solver improved P1's outcome: {} ({}%)",
        p1_solver_wins,
        (p1_solver_wins as f64 / num_of_games as f64 * 100.0).round()
    );
    println!(
        "Games where solver worsened P1's outcome: {} ({}%)",
        no_solver_wins,
        (no_solver_wins as f64 / num_of_games as f64 * 100.0).round()
    );
    println!(
        "Games where solver made no difference: {} ({}%)",
        equal_outcomes,
        (equal_outcomes as f64 / num_of_games as f64 * 100.0).round()
    );

    // Print additional statistics
    println!("\nADDITIONAL STATISTICS:");

    // Starting vs not starting
    if solver_starting_games > 0 {
        println!(
            "Solver starting: Won {} out of {} games ({}%)",
            solver_starting_wins,
            solver_starting_games,
            (solver_starting_wins as f64 / solver_starting_games as f64 * 100.0).round()
        );
    }

    if solver_not_starting_games > 0 {
        println!(
            "Solver not starting: Won {} out of {} games ({}%)",
            solver_not_starting_wins,
            solver_not_starting_games,
            (solver_not_starting_wins as f64 / solver_not_starting_games as f64 * 100.0).round()
        );
    }

    // Starting advantage
    if solver_starting_games > 0 && solver_not_starting_games > 0 {
        let starting_win_rate = solver_starting_wins as f64 / solver_starting_games as f64;
        let not_starting_win_rate =
            solver_not_starting_wins as f64 / solver_not_starting_games as f64;
        println!(
            "Starting advantage: {}%",
            ((starting_win_rate - not_starting_win_rate) * 100.0).round()
        );
    }

    // Greedy vs Solver
    if greedy_vs_solver_games > 0 {
        println!("\nGREEDY VS SOLVER COMPARISON:");
        println!(
            "Solver outperformed greedy: {} games ({}%)",
            solver_wins,
            (solver_wins as f64 / greedy_vs_solver_games as f64 * 100.0).round()
        );
        println!(
            "Greedy outperformed solver: {} games ({}%)",
            greedy_wins,
            (greedy_wins as f64 / greedy_vs_solver_games as f64 * 100.0).round()
        );
        println!(
            "Tied performance: {} games ({}%)",
            greedy_solver_ties,
            (greedy_solver_ties as f64 / greedy_vs_solver_games as f64 * 100.0).round()
        );
    }

    // Score statistics
    if num_of_games > 0 {
        println!("\nSCORE STATISTICS:");
        println!(
            "Average score difference with solver: {:.2}",
            total_solver_score_diff as f64 / num_of_games as f64
        );
        println!(
            "Average score difference without solver: {:.2}",
            total_regular_score_diff as f64 / num_of_games as f64
        );
        println!(
            "Average improvement with solver: {:.2}",
            (total_solver_score_diff - total_regular_score_diff) as f64 / num_of_games as f64
        );
        println!(
            "Maximum improvement with solver: {}",
            max_solver_improvement
        );
        println!("Maximum worsening with solver: {}", max_solver_worsening);
    }

    // Game length statistics
    if num_of_games > 0 {
        println!("\nGAME LENGTH STATISTICS:");
        println!(
            "Average moves with solver: {:.2}",
            total_moves_with_solver as f64 / num_of_games as f64
        );
        println!(
            "Average moves without solver: {:.2}",
            total_moves_without_solver as f64 / num_of_games as f64
        );
        println!(
            "Maximum moves in a game with solver: {}",
            max_moves_with_solver
        );
        println!(
            "Maximum moves in a game without solver: {}",
            max_moves_without_solver
        );
    }

    println!("---- TOTAL STATS");
    println!("Player 1 wins with solver: {}", p1_wins_solver);
    println!("Player 1 wins without solver: {}", p1_wins_no_solver);
    println!(
        "Average thinking time: {:.2} seconds",
        thinking_time_total / moves_total as f64
    );
}

fn play_endgame_with_solver(game_state: &mut GameState) -> usize {
    let mut pass_count = 0;

    let mut moves_made = 0;

    while pass_count < 2 {
        moves_made += 1;

        let result = if game_state.turn == 0 {
            // Player 1 uses minimax/endgame solver
            // This will automatically use the minimax function when letter bag is empty
            play_best_play(game_state)
        } else {
            // Player 2 uses greedy strategy
            play_greedy(game_state)
        };

        match result {
            MoveType::PlaceWord(_) => {
                pass_count = 0;
            }
            MoveType::Exchange => {
                pass_count = 0;
            }
            MoveType::Pass => {
                pass_count += 1;
            }
            MoveType::GameOver => {
                break;
            }
        }
    }

    moves_made
}

fn play_endgame_without_solver(game_state: &mut GameState) -> usize {
    let mut pass_count = 0;

    let mut moves_made = 0;

    while pass_count < 2 {
        moves_made += 1;

        // Both players use greedy strategy
        let result = play_greedy(game_state);

        match result {
            MoveType::PlaceWord(_) => {
                pass_count = 0;
            }
            MoveType::Exchange => {
                pass_count = 0;
            }
            MoveType::Pass => {
                pass_count += 1;
            }
            MoveType::GameOver => {
                break;
            }
        }
    }

    moves_made
}

// A simplified greedy player that just plays the highest-scoring move
fn play_greedy(game_state: &mut GameState) -> MoveType {
    let plays = get_all_plays(game_state);

    if plays.len() > 0 {
        let best_play = plays[0].clone();
        play_move(game_state, &best_play);

        // Check if game is over
        if game_state.racks.0.is_empty() || game_state.racks.1.is_empty() {
            // Calculate final scoring
            let (current_player_score, other_player_score) = match game_state.turn {
                0 => (&mut game_state.scores.0, &mut game_state.scores.1),
                _ => (&mut game_state.scores.1, &mut game_state.scores.0),
            };

            let opponent_rack = if game_state.turn == 0 {
                &game_state.racks.1
            } else {
                &game_state.racks.0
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
        game_state.turn = 1 - game_state.turn;
        return MoveType::PlaceWord(best_play);
    } else {
        // No valid moves, pass
        game_state.turn = 1 - game_state.turn;
        return MoveType::Pass;
    }
}
