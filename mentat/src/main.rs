// main code taken from the Rust Books

use std::env;
use std::process;
use std::sync::Arc;

use actix_cors::Cors;
use actix_web::http::Error;
use actix_web::{post, web, App, HttpResponse, HttpServer, Responder};
use mentat::board::create_multiplier_board;
use mentat::board::BoardPosition;
use mentat::board::Direction;
use mentat::board::ScrabbleBoard;
use mentat::board::GRID_SIZE;
use mentat::dictionary;
use mentat::dictionary::Dictionary;
use mentat::gaddag::JokerPositions;
use mentat::simulation::get_all_plays;
use mentat::simulation::init_game;
use mentat::simulation::load_rack_leaves;
use mentat::simulation::preprocess_rack_leaves;
use mentat::simulation::simulate;
use mentat::simulation::GameState;
use mentat::ScrabblePlay;
use mentat::{load_dictionary, Config};
use serde::{Deserialize, Serialize};

use dotenv::dotenv;
use lazy_static::lazy_static;

lazy_static! {
    static ref PORT: String = {
        dotenv().ok();
        env::var("PORT").unwrap_or_else(|_| "8080".to_string())
    };
}

#[derive(Deserialize)]
struct MoveRequest {
    board: Vec<Vec<char>>,
    rack: std::collections::HashMap<char, usize>,
    num_moves: usize,
}

#[derive(Serialize)]
struct ExperimentMove {
    word: String,
    position: String,
    score: usize,
}

#[derive(Serialize)]
struct MoveResponse {
    valid_moves: Vec<String>,
    num_moves: usize,
    message: String,
}

#[post("/find_moves")]
async fn find_moves(
    dict: web::Data<Arc<Dictionary>>,
    req: web::Json<MoveRequest>,
) -> impl Responder {
    // 1. Reconstruct board and rack from the request.
    let mut multiplier_board = create_multiplier_board();
    let mut board = ScrabbleBoard::new(&dict, &multiplier_board);
    let mut rack: HashMap<char, usize> = HashMap::new();

    for row in 0..req.board.len() {
        for col in 0..req.board[row].len() {
            let c = req.board[row][col];
            if c == '.' {
                continue;
            }
            board.place_tile((row, col), c).unwrap();
        }
    }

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
    let mut plays = get_all_plays(&mut game_state);

    // sort by play.
    plays.sort_by(|a, b| b.score.cmp(&a.score));
    // return only num_moves best moves
    if plays.len() > req.num_moves {
        plays.truncate(req.num_moves);
    }

    // print plays
    /* println!("Plays:");
    for play in &plays {
        println!("{}: {} at {:?}, ", play.word, play.score, play.position);
        match play.direction {
            Direction::Horizontal => {
                println!("Horizontal");
            }
            Direction::Vertical => {
                println!("Vertical");
            }
        }
    } */

    // 3. Collect valid moves.

    let mut experimental_moves = Vec::new();

    for play in &plays {
        let mut position = String::new();
        for i in 0..GRID_SIZE {
            for j in 0..GRID_SIZE {
                if play.position == (i, j) {
                    match play.direction {
                        Direction::Horizontal => {
                            position.push_str(&format!("{}{}", (i as u8 + b'A') as char, j + 1));
                        }
                        Direction::Vertical => {
                            position.push_str(&format!("{}{}", i + 1, (j as u8 + b'A') as char));
                        }
                    }
                }
            }
        }

        let experimental_move = ExperimentMove {
            word: play.word.clone(),
            position,
            score: play.score,
        };
        experimental_moves.push(experimental_move);
    }

    game_state.current_board.display();

    let mut strings = Vec::new();

    // convert experimental_moves to {points} {coords} {word}
    for play in &experimental_moves {
        let mut s = String::new();
        s.push_str(&format!("{} {} {}", play.position, play.word, play.score));
        strings.push(s);
    }

    let response = MoveResponse {
        num_moves: plays.len(),
        valid_moves: strings,
        message: "Moves generated successfully.".into(),
    };

    HttpResponse::Ok().json(response)
}

#[post("/simulate/{num_of_times}")]
async fn simulate_moves(
    path: web::Path<usize>,
    dict: web::Data<Arc<Dictionary>>,
) -> impl Responder {
    let num_of_times = path.into_inner();
    simulate(&dict, num_of_times);

    HttpResponse::Ok().body("Simulation complete.")
}

#[derive(Deserialize)]
struct DictionaryRequest {
    words: Vec<String>,
}

#[derive(Serialize)]
struct DictionaryResponse {
    invalid_words: Vec<String>,
    message: String,
}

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
            invalid_words.push(word.clone());
        }
    }

    // Create the response
    let message = if invalid_words.is_empty() {
        "All words are valid.".to_string()
    } else {
        format!("Found {} invalid words.", invalid_words.len())
    };

    let response = DictionaryResponse {
        invalid_words,
        message,
    };

    HttpResponse::Ok().json(response)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load configuration and dictionary
    let config: Config = Config::build(env::args()).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {}", err);
        process::exit(1);
    });

    let dictionary = load_dictionary(&config.dict_path);
    /* let mut dictionary = Dictionary::gaddag();
    dictionary.insert("NEVYČÍSLILO"); */

    let dict_data = Arc::new(dictionary);

    println!("Starting server at http://127.0.0.1:8080!!!");

    // Start HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(dict_data.clone()))
            .wrap(Cors::permissive())
            .service(find_moves)
            .service(simulate_moves)
            .service(dictionary_check)
    })
    .bind(format!("0.0.0.0:{}", *PORT))?
    .run()
    .await
}
