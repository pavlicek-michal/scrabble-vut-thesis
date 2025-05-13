# Skrebl.cz backend

Backend server for the Skrebl.cz project - a Czech Scrabble online game.

## Overview

This backend provides RESTful APIs and WebSocket support for a multiplayer Scrabble online game with support for both human vs human and human vs AI gameplay. It is built using FastAPI and utilizes SQLite for data storage.

Upon running the server, there is a documentation available at `/docs` where you can explore the API endpoints and their functionalities.

## Features

-   **User Authentication**: JWT-based authentication with email and password
-   **Matchmaking System**: Automatic pairing of players for multiplayer games
-   **WebSocket Support**: Real-time game updates and communication
-   **AI Opponent**: Play against computer players with different difficulty levels
-   **Game Management**: Complete game state tracking, move history, and scoring

## Tech Stack

-   **Framework**: FastAPI
-   **Database**: SQLite with SQLAlchemy (async)
-   **Authentication**: JWT tokens with HTTP-only cookies
-   **WebSocket**: FastAPI WebSocket support

## Installation

1. Clone the repository
2. Create a virtual environment
3. Install dependencies:

```bash
pip install -r requirements.txt
```

4. Run the server:

```bash
python main.py
```

Note: for local development, change a line in `account_routes.py` from 'domain="skrebl.cz"' to 'domain=None'.

## API Endpoints

### Authentication

#### POST `/register/`

Register a new user account.

**Request Body:**

```json
{
    "nickname": "username",
    "email": "user@email.com",
    "password": "password123"
}
```

**Response:**

```json
{
    "msg": "User registered successfully",
    "id": "user_id"
}
```

#### POST `/login/`

Authenticate user and receive JWT token.

**Request Body:** Form data

-   `username`: Email address
-   `password`: User password

**Response:**

-   Sets HTTP-only cookie with JWT token
-   Returns user information

### Game Management

#### POST `/matchmake/`

Queue for a multiplayer game.

**Request Body:**

```json
{
    "id": "player_id"
}
```

**Response:**

```json
{
    "status": "matched",
    "game_id": "uuid-game-id"
}
```

### PC Game Endpoints

#### POST `/start_pc_game/`

Start a game against AI opponent.

**Response:**

```json
{
    "status": "matched",
    "game_id": "uuid-game-id",
    "rack": "ABCDEFG",
    "moves": [],
    "letter_bag": "A A B C D E..."
}
```

#### POST `/send_move`

Send a move in a game against AI.

**Request Body:**

```json
{
    "gameId": "uuid",
    "difficulty": "3",
    "move": {
        "type": "play",
        "scrabbleNotation": {
            "word": "SLOVO",
            "coords": {"row": 7, "col": "H"},
            "direction": "horizontal",
            "points": 15
        },
        "playedTiles": [...]
    }
}
```

## WebSocket Endpoints

### `/ws/connect/{player_id}/`

Establish WebSocket connection for matchmaking.

### `/ws/game/{game_id}/{player_id}/`

Join active game WebSocket.

**Incoming Message Types:**

-   `play`: Submit a word move
-   `skip`: Pass turn
-   `exchange`: Exchange letters
-   `resign`: Forfeit game

**Outgoing Message Types:**

-   `your_turn`: It's your turn to play
-   `opponent_turn`: Waiting for opponent
-   `opponent_played`: Opponent made a move
-   `rack_update`: New letters for your rack
-   `game_over`: Game has ended

## Database Models

### User

-   ID (UUID)
-   Nickname
-   Email
-   Hashed password
-   Avatar URL

### Game

-   ID (UUID)
-   Player 1 ID
-   Player 2 ID
-   Player points
-   Letter bag
-   Player racks
-   Created/updated timestamps

### Move

-   ID (auto-increment)
-   Game ID
-   Row and column
-   Direction
-   Points
-   Word
-   Move type
-   Player ID
-   Current rack

## Project Information

Created by Michal Pavlíček, 2025, as a part of his bachelor thesis at VUT Brno, Czech Republic.

## Disclaimer

This README was generated with the help of [Claude](https://claude.ai) by Anthropic.
