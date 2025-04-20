use std::collections::HashMap;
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
use mentat::simulation::simulate;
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
struct MoveResponse {
    valid_moves: Vec<ScrabblePlay>,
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

    // 2. Invoke your existing logic from the Scrabble AI.
    let mut plays: Vec<ScrabblePlay> = vec![];
    let mut generated_words: Vec<(String, BoardPosition, JokerPositions)> = vec![];

    board.get_anchors();
    board.display();

    for row in 0..GRID_SIZE {
        generated_words.extend(dict.row_plays(&board, &rack, row));
    }

    for (word, pos, jokers) in generated_words.iter() {
        let score = board.calculate_score(pos, &word, Direction::Horizontal, jokers, true);

        // notation word represents jokers as lowercase
        // and already placed tiles in ()
        let mut notation_word = String::new();
        let mut curr_pos = *pos;
        for letter in word.clone().chars() {
            if letter.is_uppercase() {
                // check if joker
                if jokers.contains(&curr_pos) {
                    notation_word.push(letter.to_lowercase().next().unwrap());
                } else {
                    notation_word.push(letter);
                }
            } else if letter.is_lowercase() {
                notation_word.push('(');
                // check if joker
                if jokers.contains(&curr_pos) {
                    notation_word.push(letter.to_lowercase().next().unwrap());
                } else {
                    notation_word.push(letter);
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
    board = board.transpose();
    board.get_anchors();
    board.display();

    for col in 0..GRID_SIZE {
        generated_words.extend(dict.row_plays(&board, &rack, col));
    }

    for (word, pos, jokers) in generated_words.iter() {
        let score = board.calculate_score(pos, &word, Direction::Horizontal, jokers, true);

        // notation word represents jokers as lowercase
        // and already placed tiles in ()
        let mut notation_word = String::new();
        let mut curr_pos = *pos;
        for letter in word.clone().chars() {
            if letter.is_uppercase() {
                // check if joker
                if jokers.contains(&curr_pos) {
                    notation_word.push(letter.to_lowercase().next().unwrap());
                } else {
                    notation_word.push(letter);
                }
            } else if letter.is_lowercase() {
                notation_word.push('(');
                // check if joker
                if jokers.contains(&curr_pos) {
                    notation_word.push(letter.to_lowercase().next().unwrap());
                } else {
                    notation_word.push(letter);
                }
                notation_word.push(')');
            }

            curr_pos.1 += 1;
        }

        let rack_leave = rack.clone();

        let play = ScrabblePlay {
            word: notation_word,
            position: *pos,
            direction: Direction::Vertical,
            joker_positions: jokers.to_vec(),
            score,
        };
        plays.push(play);
    }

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

    let response = MoveResponse {
        num_moves: plays.len(),
        valid_moves: plays,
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
struct WordRequest {
    word: String,
}

#[post("/test")]
async fn test_route(
    dict: web::Data<Arc<Dictionary>>,
    req: web::Json<WordRequest>,
) -> impl Responder {
    HttpResponse::Ok().body(format!("Word found: {}", dict.contains(&req.word)))
}

// First, let's define a request and response struct for the dictionary endpoint
#[derive(Deserialize)]
struct DictionaryRequest {
    words: Vec<String>,
}

#[derive(Serialize)]
struct DictionaryResponse {
    invalid_words: Vec<String>,
    message: String,
}

// Now let's implement the dictionary endpoint handler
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

    let dict_data = Arc::new(dictionary);

    println!("Starting server at http://127.0.0.1:8080!!!");

    // Start HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(dict_data.clone()))
            .wrap(Cors::permissive())
            .service(find_moves)
            .service(test_route)
            .service(simulate_moves)
            .service(dictionary_check)
    })
    .bind(format!("0.0.0.0:{}", *PORT))?
    .run()
    .await
}
