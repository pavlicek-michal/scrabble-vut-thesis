# Mentat, the AI engine of Slovosled

A Scrabble AI engine written in Rust, designed as part of a Bachelor's thesis at VUT Brno. It is a library used by the server in `../backend`.

## Features

-   **Czech Scrabble Support**: Fully implements Czech alphabet with proper tile values and distributions
-   **GADDAG Algorithm**: Efficient word generation using Generative Acyclic Word Graph
-   **Multiple Search Strategies**:
    -   Greedy (score-maximizing) moves
    -   Static analysis for rack leave evaluation
    -   Monte Carlo simulations
    -   Minimax with alpha-beta pruning (experimental)

## Architecture

The project consists of several key modules:

-   **engine.rs**: Entry point: the `Engine` with a dictionary, a `Position` and a `Strategy`
-   **board.rs**: Game board implementation with multiplier tiles
-   **dictionary.rs**: Word dictionary with GADDAG support
-   **gaddag.rs**: Generative Acyclic Word Graph data structure for word generation
-   **simulation.rs**: Game simulation and strategy implementations
-   **notation.rs**: Game notation parsing
-   **char_utils.rs**: Character utilities

## Usage

```rust
let engine = Engine::load(Path::new("dictionary.txt"), Path::new("rack_leaves.txt"))?;
let plays = engine.find_moves(&position, Strategy::Static, 20); // best first
```

`Strategy` is `Greedy`, `Static` or `Deep` (Monte Carlo, minimax once the bag is empty).

## Game Strategy

The AI employs multiple strategies:

1. **Greedy Play**: Selects moves that maximize immediate score.

2. **Static Analysis**: Evaluates rack leave quality based on:

    - Vowel/consonant ratio (ideal: 40/60)
    - Historical rack leave performance
    - Joker value consideration

3. **Monte Carlo Simulation**: Simulates multiple game scenarios 2-ply ahead to evaluate potential moves.

4. **Minimax**: Recursive game tree search for endgame situations with Alpha-Beta pruning.

## Project Information

Created by Michal Pavlíček, 2025, as a part of his bachelor thesis at VUT Brno, Czech Republic.

## Disclaimer

This README was generated with the help of [Claude](https://claude.ai) by Anthropic.
