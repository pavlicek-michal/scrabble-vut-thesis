use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Write},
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
}

impl<'a> GameState<'a> {
    pub fn new(
        dictionary: &'a Dictionary,
        current_board: ScrabbleBoard<'a>,
        racks: (Rack, Rack),
        scores: (usize, usize),
        turn: usize,
        rack_leaves: &'a Vec<RackLeaveInfo>,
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

        let rack_leaves_map = preprocess_rack_leaves(rack_leaves);

        GameState {
            dictionary,
            current_board,
            racks,
            scores,
            turn,
            letter_bag,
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

// Add this function to convert rack to string key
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

pub fn init_game<'a>(
    dict: &'a Dictionary,
    multiplier_board: &'a MultiplierBoard,
    rack_leave_infos: &'a Vec<RackLeaveInfo>,
) -> GameState<'a> {
    let board = ScrabbleBoard::new(dict, multiplier_board);
    let rack_1: Rack = HashMap::new();
    let rack_2: Rack = HashMap::new();

    let mut game_state = GameState::new(dict, board, (rack_1, rack_2), (0, 0), 0, rack_leave_infos);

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

    // println!("Rack leave: {:?}", rack_leave);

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

    if game_info.letter_bag.len() == 0 {
        game_info.rack_leaves.push(RackLeave {
            leave: HashMap::new(),
            whos_turn: game_info.turn,
            which_turn: game_info.rack_leaves.len(),
            curr_score: 0,
        });

        return;
    }

    // note down current rack leave
    let rack_leave = RackLeave {
        leave: rack_leave,
        whos_turn: game_info.turn,
        which_turn: game_info.rack_leaves.len(),
        curr_score: if game_info.turn == 0 {
            game_info.scores.0
        } else {
            game_info.scores.1
        },
    };

    game_info.rack_leaves.push(rack_leave.clone());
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
        }
    }
}

pub fn play_best_play<'a, 'b>(game_info: &'a mut GameState<'b>) -> MoveType {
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
            score,
            value: score as f64,
            rack_leave: rack_leave,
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
            score,
            value: score as f64,
            rack_leave: rack_leave,
        };
        plays.push(play);
    }

    // transpose board back
    game_info.current_board = game_info.current_board.transpose();

    static_analysis(game_info, &mut plays);

    game_info.game_length += 1;

    // clone best play
    if plays.len() > 0 {
        let best_play = if game_info.turn == 0 {
            println!(
                "Player 1 played word {} with score: {}",
                plays[0].word, plays[0].score
            );
            plays
                .iter()
                .max_by(|a, b| a.score.cmp(&b.score))
                .unwrap()
                .clone()
        } else {
            println!(
                "Player 2 played word {} with score: {}",
                plays[0].word, plays[0].score
            );
            plays
                .iter()
                .max_by(|a, b| a.score.cmp(&b.score))
                .unwrap()
                .clone()
        };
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

pub fn merge_rack_leaves(
    rack_leaves_infos: &mut Vec<RackLeaveInfo>,
    rack_leaves: &Vec<RackLeave>,
    final_score: (usize, usize),
) {
    // for each rack_leave in rack_leaves calculate what is the score between its current_score and the final
    // then update infos based on the result
    for rack_leave in rack_leaves.iter() {
        if rack_leave.leave.len() == 0 {
            continue;
        }
        let mut count = 0;
        for (_, value) in rack_leave.leave.iter() {
            count += value;
        }
        if count > 3 {
            continue;
        }

        let mut found = false;
        for rack_leave_info in rack_leaves_infos.iter_mut() {
            if rack_leave.leave == rack_leave_info.leave {
                found = true;
                rack_leave_info.times_seen += 1;

                // average is calculcated by (final_score - current_score) / ((total_turns - which_turn) / 2)
                let mut total_average_score = 0;
                let divisor = ((rack_leaves.len() - rack_leave.which_turn) / 2).max(1);

                if rack_leave.whos_turn == 0 {
                    if rack_leave.curr_score > final_score.0 {
                        println!("What the fuck: {:?}", rack_leave);
                        total_average_score += 0;
                    } else {
                        total_average_score += (final_score.0 - rack_leave.curr_score) / divisor;
                    }
                } else {
                    if rack_leave.curr_score > final_score.1 {
                        println!("What the fuck: {:?}", rack_leave);
                        total_average_score += 0;
                    } else {
                        total_average_score += (final_score.1 - rack_leave.curr_score) / divisor;
                    }
                }
                rack_leave_info.total_average_score += total_average_score;
            }
        }
        if !found {
            let mut total_average_score = 0;
            let divisor = ((rack_leaves.len() - rack_leave.which_turn) / 2).max(1);

            if rack_leave.whos_turn == 0 {
                if rack_leave.curr_score > final_score.0 {
                    println!("What the fuck: {:?}", rack_leave);
                    total_average_score += 0;
                } else {
                    total_average_score += (final_score.0 - rack_leave.curr_score) / divisor;
                }
            } else {
                if rack_leave.curr_score > final_score.1 {
                    println!("What the fuck2: {:?}", rack_leave);
                    total_average_score += 0;
                } else {
                    total_average_score += (final_score.1 - rack_leave.curr_score) / divisor;
                }
            }
            /* println!(
                "Rack leave: {:?}, current_score: {}, which_turn: {}, total_turns: {} divisor: {}",
                rack_leave.leave,
                rack_leave.curr_score,
                rack_leave.which_turn,
                rack_leaves.len(),
                divisor
            ); */

            let info = RackLeaveInfo {
                leave: rack_leave.leave.clone(),
                times_seen: 1,
                total_average_score,
            };
            rack_leaves_infos.push(info);
        }
    }
}

fn load_rack_leaves() -> Vec<RackLeaveInfo> {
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

    let mut pass_count = 0;
    let mut p1_wins = 0;
    let mut p2_wins = 0;
    let mut draws = 0;
    let mut total_p1_score = 0;
    let mut total_p2_score = 0;
    let mut game_lengths = 0;

    let rack_leave_infos = load_rack_leaves();

    // simulate 100 games
    for n in 0..num_of_games {
        let mut game_state: GameState = init_game(&dict, &multiplier_board, &rack_leave_infos);
        let mut m = 0;
        loop {
            m += 1;
            let result = play_best_play(&mut game_state);
            let mut game_over = false;

            match result {
                MoveType::PlaceWord(_) => {
                    pass_count = 0;
                }
                MoveType::Exchange => {
                    println!("Player {} exchanged letters", game_state.turn + 1);
                    pass_count += 1;
                }
                MoveType::Pass => {
                    println!("Player {} passed", game_state.turn + 1);
                    pass_count += 1;
                }
                MoveType::GameOver => {
                    game_over = true;
                }
            }
            if pass_count >= 3 || game_over {
                println!("GAME {} OVER", n + 1);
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
    println!("Average game length: {}", game_lengths / num_of_games);
    println!(
        "Average move score: {}",
        (total_p1_score + total_p2_score) / game_lengths
    );
}
