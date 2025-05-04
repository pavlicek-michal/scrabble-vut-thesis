/*
 * Mentat - A Scrabble AI
 * Created as a part of Bachelor's thesis at VUT Brno
 * Author: Michal Pavlíček xpavlim00
 * Description: This is a file that contains the main function for the Mentat Scrabble AI
 *              and exposes the API for the backend.
 */

use std::collections::HashMap;
use std::env;
use std::process;
use std::sync::Arc;

use actix_cors::Cors;
use actix_web::{post, web, App, HttpResponse, HttpServer, Responder};
use dotenv::dotenv;
use lazy_static::lazy_static;

use mentat::board::create_multiplier_board;
use mentat::board::Direction;
use mentat::board::ScrabbleBoard;
use mentat::dictionary::Dictionary;
use mentat::simulation::get_all_plays;
use mentat::simulation::load_rack_leaves;
use mentat::simulation::preprocess_rack_leaves;
use mentat::simulation::static_analysis;
use mentat::simulation::GameState;
use mentat::ScrabblePlay;
use mentat::{load_dictionary, Config};
use serde::{Deserialize, Serialize};

/* Load .env file for PORT */
lazy_static! {
    static ref PORT: String = {
        dotenv().ok();
        env::var("PORT").unwrap_or_else(|_| "8080".to_string())
    };
}

/**
 * Struct for API request to find moves.
 * @param board: The board as a 2D vector of characters.
 * @param rack: The rack as a HashMap of characters and their counts.
 * @param num_moves: The number of moves to return.
 * @param version: The version of the algorithm to use.
 */
#[derive(Deserialize)]
struct MoveRequest {
    board: Vec<Vec<char>>,
    rack: std::collections::HashMap<char, usize>,
    num_moves: usize,
    version: usize, // 0 is for greedy algorithm, 1 is for static analysis
}

/**
 * Struct for API response to find moves.
 * @param valid_moves: The valid moves as a vector of ScrabblePlay.
 * @param num_moves: The number of moves found.
 * @param message: A message indicating the status of the request.
 */
#[derive(Serialize)]
struct MoveResponse {
    valid_moves: Vec<ScrabblePlay>,
    num_moves: usize,
    message: String,
}

/**
 * API endpoint to find best moves for the given board and rack.
 * @param dict: The dictionary to use for validation.
 * @param req: The request containing the board and rack.
 * @return: A response containing the valid moves and the number of moves found.
 */
#[post("/find_moves")]
async fn find_moves(
    dict: web::Data<Arc<Dictionary>>,
    req: web::Json<MoveRequest>,
) -> impl Responder {
    // reconstruct board and rack from the request.
    let multiplier_board = create_multiplier_board();
    let mut board = ScrabbleBoard::new(&dict, &multiplier_board);
    let mut rack: HashMap<char, usize> = HashMap::new();

    // reconstruct the board from the request
    for row in 0..req.board.len() {
        for col in 0..req.board[row].len() {
            let c = req.board[row][col];
            if c == '.' {
                continue;
            }
            board.place_tile((row, col), c).unwrap();
        }
    }

    // reconstruct the rack from the request
    for (&c, &count) in &req.rack {
        rack.insert(c, count);
    }

    let rack_leave_infos = load_rack_leaves();

    let mut game_state = GameState::new(
        &dict,
        board,
        (rack.clone(), rack),
        (0, 0),
        0,
        preprocess_rack_leaves(&rack_leave_infos),
    );

    // find all plays
    let mut plays = get_all_plays(&mut game_state);

    if req.version >= 1 {
        println!("Version 1: Using static analysis to prune the search space.");
        // use static analysis to prune the search space.
        static_analysis(&mut game_state, &mut plays);
    }

    // sort by play.
    if req.version == 0 {
        plays.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
    } else {
        plays.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap());
    }
    // return only num_moves best moves
    if plays.len() > req.num_moves {
        plays.truncate(req.num_moves);
    }

    // Create the response
    let response = MoveResponse {
        num_moves: plays.len(),
        valid_moves: plays,
        message: "Moves generated successfully.".into(),
    };

    HttpResponse::Ok().json(response)
}

/**
 * API endpoint to check if the words are valid according to the dictionary.
 * @param dict: The dictionary to use for validation.
 * @param req: The request containing the words to check.
 * @return: A response containing the invalid words and a message.
 */
#[derive(Deserialize)]
struct DictionaryRequest {
    words: Vec<String>,
}

/**
 * Struct for API response to dictionary check.
 * @param invalid_words: The invalid words as a vector of strings.
 * @param message: A message indicating the status of the request.
 */
#[derive(Serialize)]
struct DictionaryResponse {
    invalid_words: Vec<String>,
    message: String,
}

/**
 * API endpoint to check if the words are valid according to the dictionary.
 * @param dict: The dictionary to use for validation.
 * @param req: The request containing the words to check.
 * @return: A response containing the invalid words and a message.
 */
#[post("/dictionary")]
async fn dictionary_check(
    dict: web::Data<Arc<Dictionary>>,
    req: web::Json<DictionaryRequest>,
) -> impl Responder {
    // Check each word against the dictionary
    let mut invalid_words = Vec::new();

    for word in &req.words {
        // Convert to uppercase as the dictionary seems to work with uppercase letters
        let word_upper = word.to_uppercase();
        if !dict.contains(&word_upper) {
            // if invalid, add to the list
            invalid_words.push(word.clone());
        }
    }

    // Create the response
    let message = if invalid_words.is_empty() {
        "All words are valid.".to_string()
    } else {
        format!("Found {} invalid words.", invalid_words.len())
    };

    // Create the response
    let response = DictionaryResponse {
        invalid_words,
        message,
    };

    HttpResponse::Ok().json(response)
}

/**
 * Main function to start the server.
 * @return: A result indicating the success or failure of the operation.
 */
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load configuration and dictionary
    let config: Config = Config::build(env::args()).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {}", err);
        process::exit(1);
    });

    // Load the dictionary from the specified path as the first thing
    // then pass it to each function that needs it.
    let dictionary = load_dictionary(&config.dict_path);
    let dict_data = Arc::new(dictionary);

    println!("Starting server at http://127.0.0.1:8080!!!");

    // Start HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(dict_data.clone()))
            .wrap(Cors::permissive())
            .service(find_moves)
            .service(dictionary_check)
    })
    .bind(format!("0.0.0.0:{}", *PORT))?
    .run()
    .await
}
