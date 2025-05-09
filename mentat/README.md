# Skrebl.cz mentat AI engine

A Scrabble AI engine written in Rust, designed as part of a Bachelor's thesis at VUT Brno. It provides an intelligent game-playing engine for Czech Scrabble with HTTP API support.

Upon running the server, there is a documentation available at `http://localhost:8080/` that provides detailed information about the API endpoints and their usage.

## Features

-   **Czech Scrabble Support**: Fully implements Czech alphabet with proper tile values and distributions
-   **GADDAG Algorithm**: Efficient word generation using Generative Acyclic Word Graph
-   **Multiple Search Strategies**:
    -   Greedy (score-maximizing) moves
    -   Static analysis for rack leave evaluation
    -   Monte Carlo simulations
    -   Minimax with alpha-beta pruning (experimental)
-   **REST API**: Actix web service for move generation and dictionary validation

## Architecture

The project consists of several key modules:

-   **board.rs**: Game board implementation with multiplier tiles
-   **dictionary.rs**: Word dictionary with GADDAG support
-   **gaddag.rs**: Generative Acyclic Word Graph data structure for word generation
-   **simulation.rs**: Game simulation and strategy implementations
-   **notation.rs**: Game notation parsing
-   **char_utils.rs**: Character utilities

## API Endpoints

### POST /find_moves

Generates valid Scrabble moves for a given board state.

**Request:**

```json
{
    "board": [[".", ".", "P", "L", "A", "Y", ".", "..."]],
    "rack": { "A": 2, "C": 1, "E": 1, "S": 1, "T": 1, "R": 1 },
    "num_moves": 5,
    "version": 1 // 0 for greedy, 1 for static analysis
}
```

**Response:**

```json
{
    "valid_moves": [
        {
            "word": "MASTERS",
            "position": [7, 8],
            "score": 18,
            "value": 20.5,
            "direction": "Horizontal",
            "joker_positions": [],
            "rack_leave": { "E": 1 },
            "bingo": false,
            "player": 0
        }
    ],
    "num_moves": 5,
    "message": "Moves generated successfully."
}
```

### POST /dictionary

Validates words against the dictionary.

**Request:**

```json
{
    "words": ["VALID", "INVALID"]
}
```

**Response:**

```json
{
    "invalid_words": ["INVALID"],
    "message": "Found 1 invalid words."
}
```

## Installation & Setup

1. **Install Rust**: Make sure you have Rust installed on your system.

2. **Create Dictionary File**: Place your Czech dictionary file at the specified path.

3. **Run the server**:

```bash
cargo run -- path/to/dictionary.txt
```

The server will start on `localhost:8080` by default.

## Game Strategy

The AI employs multiple strategies:

1. **Greedy Play**: Selects moves that maximize immediate score.

2. **Static Analysis**: Evaluates rack leave quality based on:

    - Vowel/consonant ratio (ideal: 40/60)
    - Historical rack leave performance
    - Joker value consideration

3. **Monte Carlo Simulation**: Simulates multiple game scenarios 2-ply ahead to evaluate potential moves.

4. **Minimax**: Recursive game tree search for endgame situations with Alpha-Beta pruning.

## Build

```bash
cargo build --release
```

## Project Information

Created by Michal Pavlíček, 2025, as a part of his bachelor thesis at VUT Brno, Czech Republic.

## Disclaimer

This README was generated with the help of [Claude](https://claude.ai) by Anthropic.
