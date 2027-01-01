# Slovosled – Czech word game with analysis

A comprehensive Scrabble game and analysis platform for the Czech language, developed as a bachelor's thesis at VUT Brno by Michal Pavlíček, 2025.

## Project Overview

This project provides a complete Czech Scrabble gaming ecosystem with three main components:

- **Frontend**: Web-based user interface for playing and analyzing Scrabble games
- **Backend**: Server for game management, user authentication, and matchmaking
- **Mentat**: AI engine for move generation and game analysis

The platform supports multiplayer online play, single-player against AI, and detailed game analysis.

## Project Structure

### `/frontend` - SvelteKit web interface

Single page app in SvelteKit and TypeScript. Words are laid by dragging, tapping or typing. Games
against the computer, anybody online or a friend with a link. The app can be installed on a phone and
opens even without a connection. The analysis shows how much each move lost against the best one.

### `/backend` - Rust server

One program (axum) that serves the API, WebSockets and the built frontend. It checks every move,
stores accounts and games in SQLite and calls the engine directly.

### `/mentat` - Rust AI engine

A library that finds moves for the computer and the analysis:

- Word generation using a minimal GADDAG
- Values of the letters that stay on the rack, learnt from games of the engine against itself
- Monte Carlo simulations with the chance to win
- Exact search of the end of the game

See [its README](mentat/README.md) for details and measurements.

### `/dictionary` - the dictionary and Python files that make it

An unofficial list of two million forms of Czech words. Most of them come from
[MorfFlex CZ](https://ufal.mff.cuni.cz/morfflex) and may not be used commercially, see
[its README](dictionary/README.md).

### `/rack_evaluation` - Python files for getting stats about Czech dictionary and finding stats about generated rack leave file

This directory contains Python scripts for analyzing the Czech dictionary and generating statistics about rack leaves.

## Development

Requires [Rust](https://rustup.rs) and [Node.js](https://nodejs.org) 22 or newer.

```bash
./dev.sh                              # http://localhost:5173
DICTIONARY=path/to/words.txt ./dev.sh # a different dictionary, one word per line
```

Tests:

```bash
cargo test --workspace
cd frontend && npm run check && npm run lint && npm test && npm run test:e2e
```

## Deployment

```bash
(cd frontend && npm ci && npm run build)
cargo build --release
./target/release/slovosled
```

Everything runs on one address. Put it behind a proxy with HTTPS that sets `X-Forwarded-Proto` and
forwards WebSockets.

| Variable        | Default                   |                                                  |
| --------------- | ------------------------- | ------------------------------------------------ |
| `ADDRESS`       | `127.0.0.1:8000`          |                                                  |
| `DATABASE`      | `slovosled.db`            | SQLite file, created when missing                |
| `DICTIONARY`    | `dictionary/combined.dic` | one word per line                                |
| `CLAIM_SECONDS` | `600`                     | when a game left by the opponent can be won      |
| `FRONTEND`      | `frontend/build`          |                                                  |
| `LIVE_ADDRESS`  | address of the page       | where browsers open WebSockets, e.g. `https://…` |
| `PUBLIC_URL`    | the deployed application  | address of the page for links in e-mails         |
| `MAIL_CONFIG`   | no e-mails                | file with `HOST=`, `USER=` and `PASSWORD=` lines |
| `BACKUPS` | folder for a copy of the database from each of the last seven days, none by default |
| `MAIL_AFTER_SECONDS` | `300`                | when a player on turn gets an e-mail             |
| `RUST_LOG`      | `error`                   | `info` logs the start and the address            |

## Usage

Visit [slovosled.michal-pavlicek.cz](https://slovosled.michal-pavlicek.cz) to use the deployed application.

## Project Information

Created by Michal Pavlíček, 2025, as part of his bachelor thesis at VUT Brno, Czech Republic, under the supervision of Ing. Lukáš Semerád, Ph.D.

## Disclaimer

This README was generated with the help of [Claude](https://claude.ai) by Anthropic.
