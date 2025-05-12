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
use actix_web::{get, Result};
use actix_web::{post, web, App, HttpResponse, HttpServer, Responder};
use dotenv::dotenv;
use lazy_static::lazy_static;

use mentat::board::create_multiplier_board;
use mentat::board::ScrabbleBoard;
use mentat::dictionary::Dictionary;
use mentat::simulation::count_total_tiles;
use mentat::simulation::get_all_plays;
use mentat::simulation::load_rack_leaves;
use mentat::simulation::minimax;
use mentat::simulation::monte_carlo;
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
    version: usize, // 0 is for greedy algorithm, 1 is for static analysis, 2 is Monte Carlo with Minimax
    letter_bag: String,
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
 * Function to analyze the game state and find the best moves.
 * @param game_info: The current game state.
 * @param plays: The list of all possible plays.
 *
 * For simplicity and time matters only takes into consideration 3 moves and does 250 simulations per move
 */
fn monte_carlo_analysis(game_info: &mut GameState, mut plays: &mut Vec<ScrabblePlay>) {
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

    println!("Calling minimax with depth {}", depth);
    // Use minimax to find best move
    let mut minimax_moves = vec![];
    let (best_move_option, _) = minimax(
        game_info,
        depth,
        isize::MIN,
        isize::MAX,
        game_info.turn == 0,
        true,
        &mut minimax_moves,
    );

    return minimax_moves;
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
    rack_leaves: web::Data<Arc<HashMap<String, (usize, usize)>>>,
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

    let mut game_state = GameState::new(
        &dict,
        board,
        (rack.clone(), rack),
        (0, 0),
        0,
        rack_leaves.get_ref().as_ref().clone(),
    );
    // convert req.letter_bag from string to Vec<char>
    game_state.letter_bag = req.letter_bag.chars().collect();

    // find all plays
    let mut plays = get_all_plays(&mut game_state);

    if req.version >= 1 {
        // use static analysis to prune the search space.
        static_analysis(&mut game_state, &mut plays);
    }

    // sort by play.
    if req.version == 0 {
        plays.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
    } else if req.version == 1 {
        plays.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap());
    } else {
        if game_state.letter_bag.is_empty() {
            println!("Finding Alpha Beta");

            let mut moves = alpha_beta_analysis(&mut game_state);
            // sort moves by .1
            moves.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

            for mv in moves.iter_mut() {
                mv.0.value = -1.0; // signaling this is not from Monte Carlo but from Alpha Beta
                mv.0.monte_carlo_value = mv.1 as f64;
            }

            // convert moves to ScrabblePlay
            let moves: Vec<ScrabblePlay> = moves.iter().map(|(play, _)| play.clone()).collect();

            let response = MoveResponse {
                num_moves: moves.len(),
                valid_moves: moves,
                message: "Moves generated successfully.".into(),
            };

            return HttpResponse::Ok().json(response);
        } else {
            println!("Finding Monte Carlo");

            monte_carlo_analysis(&mut game_state, &mut plays);
            plays.sort_by(|a, b| {
                if a.monte_carlo_value != 0.0 && b.monte_carlo_value != 0.0 {
                    // Both have monte_carlo_value: sort by monte_carlo_value (descending)
                    b.monte_carlo_value
                        .partial_cmp(&a.monte_carlo_value)
                        .unwrap()
                } else if a.monte_carlo_value != 0.0 {
                    // Only a has monte_carlo_value: a comes first
                    std::cmp::Ordering::Less
                } else if b.monte_carlo_value != 0.0 {
                    // Only b has monte_carlo_value: b comes first
                    std::cmp::Ordering::Greater
                } else {
                    // Neither has monte_carlo_value: sort by value (descending)
                    b.value.partial_cmp(&a.value).unwrap()
                }
            });
            // return only num_moves best moves
            if plays.len() > req.num_moves {
                plays.truncate(req.num_moves);
            }
        }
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

#[get("/")]
async fn index() -> Result<HttpResponse> {
    // You can either serve a static file:
    // let path: PathBuf = "static/index.html".parse().unwrap();
    // Ok(NamedFile::open(path)?.into_response(&req))

    // Or include the HTML content directly:
    let html = r#"
    <!DOCTYPE html>
<html lang="en">
    <head>
        <meta charset="UTF-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1.0" />
        <title>Mentat - Scrabble AI API</title>
        <style>
            :root {
                --header-bg: #167b13;
                --header-text: #ecf0f1;
                --primary-color: #3498db;
                --secondary-color: #2980b9;
                --panel-bg: #f8f9fa;
                --border-color: #dee2e6;
                --method-post: #49cc90;
                --method-post-light: #e8f6f1;
                --text-color: #333;
                --light-text: #6c757d;
                --code-bg: #272822;
                --code-text: #f8f8f2;
            }

            * {
                margin: 0;
                padding: 0;
                box-sizing: border-box;
                font-family: "Segoe UI", Tahoma, Geneva, Verdana, sans-serif;
            }

            body {
                background-color: #fff;
                color: var(--text-color);
                line-height: 1.6;
            }

            header {
                background-color: var(--header-bg);
                color: var(--header-text);
                padding: 2rem 0;
                text-align: center;
            }

            .logo {
                font-size: 2.5rem;
                margin-bottom: 0.5rem;
                font-weight: 700;
            }

            .tagline {
                font-size: 1.1rem;
                opacity: 0.9;
                max-width: 800px;
                margin: 0 auto;
            }

            .container {
                max-width: 1200px;
                margin: 0 auto;
                padding: 2rem;
            }

            .welcome-block {
                margin-bottom: 3rem;
            }

            h2 {
                margin-bottom: 1rem;
                color: var(--header-bg);
                border-bottom: 1px solid var(--border-color);
                padding-bottom: 0.5rem;
            }

            .api-section {
                margin-bottom: 2rem;
            }

            .api-intro {
                margin-bottom: 2rem;
            }

            .endpoint {
                border: 1px solid var(--border-color);
                border-radius: 4px;
                margin-bottom: 2rem;
                overflow: hidden;
            }

            .endpoint-header {
                display: flex;
                align-items: center;
                padding: 1rem;
                background-color: var(--panel-bg);
                cursor: pointer;
                border-bottom: 1px solid var(--border-color);
            }

            .endpoint-header:hover {
                background-color: #eee;
            }

            .http-method {
                background-color: var(--method-post);
                color: white;
                padding: 0.3rem 0.6rem;
                border-radius: 3px;
                font-weight: bold;
                margin-right: 1rem;
                font-size: 0.8rem;
                text-transform: uppercase;
            }

            .endpoint-path {
                font-family: monospace;
                font-weight: bold;
                font-size: 1.1rem;
            }

            .endpoint-description {
                margin-left: auto;
                color: var(--light-text);
                font-size: 0.9rem;
            }

            .endpoint-content {
                padding: 1.5rem;
                background-color: white;
                border-bottom: 1px solid var(--border-color);
            }

            .parameter-table {
                width: 100%;
                border-collapse: collapse;
                margin: 1rem 0 2rem;
            }

            .parameter-table th,
            .parameter-table td {
                padding: 0.75rem;
                text-align: left;
                border: 1px solid var(--border-color);
            }

            .parameter-table th {
                background-color: var(--panel-bg);
                font-weight: 600;
            }

            .parameter-required {
                color: #e74c3c;
                margin-left: 0.25rem;
            }

            .code-block {
                background-color: var(--code-bg);
                color: var(--code-text);
                padding: 1rem;
                border-radius: 4px;
                overflow-x: auto;
                font-family: "Courier New", Courier, monospace;
                margin: 1rem 0;
            }

            .response-container {
                margin-top: 1.5rem;
            }

            .tab-header {
                display: flex;
                border-bottom: 1px solid var(--border-color);
                margin-bottom: 1rem;
            }

            .tab {
                padding: 0.5rem 1rem;
                cursor: pointer;
                border: 1px solid transparent;
                border-bottom: none;
                border-radius: 4px 4px 0 0;
                margin-right: 0.5rem;
            }

            .tab.active {
                background-color: white;
                border-color: var(--border-color);
                color: var(--primary-color);
            }

            .tab-content {
                display: none;
            }

            .tab-content.active {
                display: block;
            }

            .schema-property {
                margin-bottom: 0.5rem;
                padding-left: 1.5rem;
            }

            .property-name {
                font-weight: bold;
                color: var(--primary-color);
                font-family: monospace;
            }

            .property-type {
                color: var(--light-text);
                margin-left: 0.5rem;
                font-family: monospace;
                font-size: 0.9rem;
            }

            .property-description {
                color: var(--text-color);
                margin-left: 1rem;
                font-size: 0.9rem;
            }

            .try-btn {
                background-color: var(--method-post);
                color: white;
                border: none;
                padding: 0.5rem 1rem;
                border-radius: 4px;
                cursor: pointer;
                font-weight: bold;
                margin-top: 1rem;
            }

            .try-btn:hover {
                background-color: #3d8b77;
            }

            footer {
                background-color: var(--header-bg);
                color: var(--header-text);
                text-align: center;
                padding: 1.5rem;
                margin-top: 3rem;
            }

            code {
                background-color: var(--code-bg);
                color: var(--code-text);
                padding: 0.2rem 0.4rem;
                border-radius: 4px;
                font-family: "Courier New", Courier, monospace;
            }

            @media (max-width: 768px) {
                .endpoint-header {
                    flex-direction: column;
                    align-items: flex-start;
                }

                .endpoint-description {
                    margin-left: 0;
                    margin-top: 0.5rem;
                }

                .http-method {
                    margin-bottom: 0.5rem;
                }
            }
        </style>
    </head>
    <body>
        <header>
            <h1 class="logo">MENTAT</h1>
            <img
                src="https://skrebl.cz/_app/immutable/assets/skrebl.CKe_eOqQ.png"
                alt="SKREBL logo"
            />
            <p class="tagline">
                A Scrabble AI developed as part of a Bachelor's thesis at VUT
                Brno
            </p>
        </header>

        <div class="container">
            <div class="welcome-block">
                <h2>Welcome to Mentat API</h2>
                <p>
                    Mentat is a Scrabble AI that uses sophisticated algorithms
                    to find optimal plays based on the current board state and
                    available tiles. This API documentation provides details on
                    the available endpoints to interact with the Mentat engine.
                </p>
                <br />
                <p>
                    Created by Michal Pavlíček as part of a Bachelor's thesis at
                    VUT Brno.
                </p>
            </div>

            <div class="api-section">
                <h2>API Reference</h2>
                <div class="api-intro">
                    <p>
                        The base URL for all API endpoints is:
                        <code>http://localhost:8080</code> or
                        <code>https://mentat.skrebl.cz</code>.
                    </p>
                </div>

                <!-- First Endpoint -->
                <div class="endpoint">
                    <div class="endpoint-header">
                        <span class="http-method">POST</span>
                        <span class="endpoint-path">/find_moves</span>
                        <span class="endpoint-description"
                            >Find optimal moves for a given board and rack</span
                        >
                    </div>
                    <div class="endpoint-content">
                        <p>
                            This endpoint analyzes the current Scrabble board
                            and the available tiles in the rack to find the best
                            possible moves. It can use either a greedy algorithm
                            (maximizing immediate score) or static analysis
                            (considering future board states).
                        </p>

                        <h3>Parameters</h3>
                        <table class="parameter-table">
                            <thead>
                                <tr>
                                    <th>Name</th>
                                    <th>Type</th>
                                    <th>Description</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td>
                                        board<span class="parameter-required"
                                            >*</span
                                        >
                                    </td>
                                    <td>array</td>
                                    <td>
                                        2D array representing the current state
                                        of the Scrabble board, with '.' for
                                        empty squares
                                    </td>
                                </tr>
                                <tr>
                                    <td>
                                        rack<span class="parameter-required"
                                            >*</span
                                        >
                                    </td>
                                    <td>object</td>
                                    <td>
                                        Object mapping each tile letter to its
                                        count in the rack
                                    </td>
                                </tr>
                                <tr>
                                    <td>num_moves</td>
                                    <td>integer</td>
                                    <td>
                                        Number of top moves to return (default:
                                        10)
                                    </td>
                                </tr>
                                <tr>
                                    <td>version</td>
                                    <td>integer</td>
                                    <td>
                                        Algorithm version: 0 for greedy
                                        (score-based), 1 for static analysis
                                    </td>
                                </tr>
                            </tbody>
                        </table>

                        <h3>Request Example</h3>
                        <pre class="code-block">
{
    "board": [
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", "K", "O", "Ř", "E", "N", "Í", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."],
        [".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "."]
    ],
    "rack": {
        "L": 2,
        "A": 1,
        "E": 1,
        "N": 1,
        "T": 1,
        "S": 1
    },
    "num_moves": 2,
    "version": 0
}
</pre
                        >
                        <div class="response-container">
                            <h3>Response</h3>
                            <div class="tab-header">
                                <div class="tab active">200 OK</div>
                            </div>
                            <div class="tab-content active">
                                <p>
                                    Returns a list of valid moves sorted by
                                    score (version 0) or value (version 1).
                                </p>

                                <h4>Response Schema</h4>
                                <div class="schema-property">
                                    <span class="property-name"
                                        >valid_moves</span
                                    >
                                    <span class="property-type">array</span>
                                    <div class="property-description">
                                        Array of possible plays
                                    </div>

                                    <div class="schema-property">
                                        <span class="property-name">word</span>
                                        <span class="property-type"
                                            >string</span
                                        >
                                        <div class="property-description">
                                            The word to be played
                                        </div>
                                    </div>

                                    <div class="schema-property">
                                        <span class="property-name">row</span>
                                        <span class="property-type"
                                            >integer</span
                                        >
                                        <div class="property-description">
                                            Starting row of the play
                                        </div>
                                    </div>

                                    <div class="schema-property">
                                        <span class="property-name">col</span>
                                        <span class="property-type"
                                            >integer</span
                                        >
                                        <div class="property-description">
                                            Starting column of the play
                                        </div>
                                    </div>

                                    <div class="schema-property">
                                        <span class="property-name"
                                            >direction</span
                                        >
                                        <span class="property-type"
                                            >string</span
                                        >
                                        <div class="property-description">
                                            Direction of the play: "Across" or
                                            "Down"
                                        </div>
                                    </div>

                                    <div class="schema-property">
                                        <span class="property-name">score</span>
                                        <span class="property-type"
                                            >integer</span
                                        >
                                        <div class="property-description">
                                            Score for this play
                                        </div>
                                    </div>

                                    <div class="schema-property">
                                        <span class="property-name">value</span>
                                        <span class="property-type"
                                            >number</span
                                        >
                                        <div class="property-description">
                                            Value of this play from static
                                            analysis (only when version=1)
                                        </div>
                                    </div>
                                </div>

                                <div class="schema-property">
                                    <span class="property-name">num_moves</span>
                                    <span class="property-type">integer</span>
                                    <div class="property-description">
                                        Number of moves returned
                                    </div>
                                </div>

                                <div class="schema-property">
                                    <span class="property-name">message</span>
                                    <span class="property-type">string</span>
                                    <div class="property-description">
                                        Status message
                                    </div>
                                </div>

                                <h4>Example Response</h4>
                                <pre class="code-block">
{
  "valid_moves": [
    {
      "word": "NESTLAL(O)",
      "position": [
        4,
        0
      ],
      "score": 66,
      "value": 66.0,
      "direction": "Vertical",
      "joker_positions": [],
      "rack_leave": {},
      "bingo": true,
      "player": 0
    },
    {
      "word": "NESTLAL",
      "position": [
        6,
        8
      ],
      "score": 63,
      "value": 63.0,
      "direction": "Horizontal",
      "joker_positions": [],
      "rack_leave": {},
      "bingo": true,
      "player": 0
    }
  ],
  "num_moves": 2,
  "message": "Moves generated successfully."
}
</pre
                                >
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Second Endpoint -->
                <div class="endpoint">
                    <div class="endpoint-header">
                        <span class="http-method">POST</span>
                        <span class="endpoint-path">/dictionary</span>
                        <span class="endpoint-description"
                            >Validate words against the Scrabble
                            dictionary</span
                        >
                    </div>
                    <div class="endpoint-content">
                        <p>
                            This endpoint checks if one or more words are valid
                            according to the Scrabble dictionary used by Mentat.
                        </p>

                        <h3>Parameters</h3>
                        <table class="parameter-table">
                            <thead>
                                <tr>
                                    <th>Name</th>
                                    <th>Type</th>
                                    <th>Description</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td>
                                        words<span class="parameter-required"
                                            >*</span
                                        >
                                    </td>
                                    <td>array</td>
                                    <td>
                                        Array of strings to check against the
                                        dictionary
                                    </td>
                                </tr>
                            </tbody>
                        </table>

                        <h3>Request Example</h3>
                        <div class="code-block">
                            { "words": ["KOŘENÍ", "DUNA", "NESLOVO"] }
                        </div>

                        <div class="response-container">
                            <h3>Response</h3>
                            <div class="tab-header">
                                <div class="tab active">200 OK</div>
                            </div>
                            <div class="tab-content active">
                                <p>
                                    Returns a list of invalid words and a status
                                    message.
                                </p>

                                <h4>Response Schema</h4>
                                <div class="schema-property">
                                    <span class="property-name"
                                        >invalid_words</span
                                    >
                                    <span class="property-type">array</span>
                                    <div class="property-description">
                                        Array of words that were not found in
                                        the dictionary
                                    </div>
                                </div>

                                <div class="schema-property">
                                    <span class="property-name">message</span>
                                    <span class="property-type">string</span>
                                    <div class="property-description">
                                        Status message indicating whether all
                                        words are valid or how many invalid
                                        words were found
                                    </div>
                                </div>

                                <h4>Example Response</h4>
                                <div class="code-block">
                                    { "invalid_words": ["NESLOVO"], "message":
                                    "Found 1 invalid words." }
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>

        <footer>
            <p>
                &copy; 2025 Mentat Scrabble AI | Developed by Michal Pavlíček as
                a Bachelor's thesis at VUT Brno. This file was generated by
                Claude.
            </p>
        </footer>

        <script>
            // Simple script to make the API documentation interactive
            document.addEventListener("DOMContentLoaded", function () {
                // Make endpoint headers collapsible
                const endpointHeaders =
                    document.querySelectorAll(".endpoint-header");

                endpointHeaders.forEach((header) => {
                    header.addEventListener("click", function () {
                        const content = this.nextElementSibling;
                        content.style.display =
                            content.style.display === "none" ? "block" : "none";
                    });
                });

                // Tab switching logic
                const tabs = document.querySelectorAll(".tab");

                tabs.forEach((tab) => {
                    tab.addEventListener("click", function () {
                        // Find the parent tab-header
                        const tabHeader = this.parentElement;
                        // Find all tabs in this tab-header
                        const siblings = tabHeader.querySelectorAll(".tab");
                        // Remove active class from all siblings
                        siblings.forEach((sibling) => {
                            sibling.classList.remove("active");
                        });
                        // Add active class to clicked tab
                        this.classList.add("active");

                        // Find the tab-content container
                        const tabContentContainer =
                            tabHeader.nextElementSibling;
                        // Find the index of the clicked tab
                        const index = Array.from(siblings).indexOf(this);
                        // Find all tab contents
                        const tabContents =
                            tabContentContainer.querySelectorAll(
                                ".tab-content"
                            );
                        // Hide all tab contents
                        tabContents.forEach((content) => {
                            content.classList.remove("active");
                        });
                        // Show the tab content at the same index
                        if (tabContents[index]) {
                            tabContents[index].classList.add("active");
                        }
                    });
                });
            });
        </script>
    </body>
</html>
"#;

    Ok(HttpResponse::Ok().content_type("text/html").body(html))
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

    let rack_leave_infos = load_rack_leaves();
    let rack_leaves = preprocess_rack_leaves(&rack_leave_infos);
    let rack_leaves = Arc::new(rack_leaves);

    println!("Starting server at http://127.0.0.1:8080");

    // Start HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(dict_data.clone()))
            .app_data(web::Data::new(rack_leaves.clone()))
            .wrap(Cors::permissive())
            .service(find_moves)
            .service(index)
            .service(dictionary_check)
    })
    .bind(format!("0.0.0.0:{}", *PORT))?
    .run()
    .await
}
