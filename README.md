# Skrebl.cz - Czech Scrabble Online Platform

A comprehensive Scrabble game and analysis platform for the Czech language, developed as a bachelor's thesis at VUT Brno by Michal Pavlíček, 2025.

## Project Overview

This project provides a complete Czech Scrabble gaming ecosystem with three main components:

-   **Frontend**: Web-based user interface for playing and analyzing Scrabble games
-   **Backend**: Server for game management, user authentication, and matchmaking
-   **Mentat**: AI engine for move generation and game analysis

The platform supports multiplayer online play, single-player against AI, and detailed game analysis.

## Project Structure

### `/frontend` - SvelteKit Web Interface

The frontend provides a responsive user interface built with SvelteKit and Svelte 5.

**Features:**

-   User authentication (login/registration)
-   Interactive game board with drag-and-drop tile placement
-   Real-time multiplayer via WebSockets
-   Computer opponent with various difficulty levels
-   Game analysis tools
-   Responsive design for both desktop and mobile

### `/backend` - FastAPI Server

The backend server handles game logic, user management, and real-time communication.

**Features:**

-   RESTful API with FastAPI
-   WebSocket support for real-time gameplay
-   JWT-based authentication
-   Matchmaking system
-   Game state management
-   Database for user accounts and game history

### `/mentat` - Rust AI Engine

The AI engine (named "mentat") powers computer opponents and game analysis.

**Features:**

-   Czech Scrabble dictionary support
-   Efficient word generation using GADDAG algorithm
-   Multiple AI strategies:
    -   Greedy (score-maximizing) algorithm
    -   Static analysis for rack leave evaluation
    -   Monte Carlo simulations
    -   Minimax with alpha-beta pruning for endgames
-   REST API for integration with the main application

### `/dictionary` - Python files for creating a temporary unofficial dictionary

This directory contains Python scripts for generating a temporary unofficial dictionary for the AI engine.

### `/rack_evaluation` - Python files for getting stats about Czech dictionary and finding stats about generated rack leave file

This directory contains Python scripts for analyzing the Czech dictionary and generating statistics about rack leaves.

## Technical Implementation

-   **Frontend**: SvelteKit, CSS with responsive design
-   **Backend**: Python, FastAPI, SQLite with SQLAlchemy
-   **AI Engine**: Rust, Actix web framework
-   **Communication**: WebSockets for real-time gameplay, HTTP for AI analysis
-   **Rack Evaluation**: Python scripts

## Installation & Setup

### Frontend

```bash
cd frontend
npm install
npm run dev
```

### Backend

```bash
cd backend
pip install -r requirements.txt
python main.py
```

### Mentat AI

```bash
cd mentat
cargo run -- path/to/dictionary.txt
```

## Usage

Visit [skrebl.cz](https://skrebl.cz) to use the deployed application.

## Project Information

Created by Michal Pavlíček, 2025, as part of his bachelor thesis at VUT Brno, Czech Republic, under the supervision of Ing. Lukáš Semerád, Ph.D.

## Disclaimer

This README was generated with the help of [Claude](https://claude.ai) by Anthropic.
