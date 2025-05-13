# Skrebl.cz Frontend

Frontend web application for the Skrebl.cz project - a Czech version of Scrabble online game.

## Overview

This frontend provides a responsive web interface for playing the Skrebl game, supporting both multiplayer and single-player against AI modes. It is built using SvelteKit.

## Features

- **User Authentication**: Complete login/registration system with session management
- **Game Board**: Interactive 15x15 Scrabble board with drag-and-drop tile placement
- **Multiplayer Support**: Real-time gameplay via WebSockets
- **AI Opponent**: Play against computer with various difficulty levels
- **Game Analysis**: Review games move-by-move with the analysis tool
- **Responsive Design**: Works on both desktop and mobile devices

## Tech Stack

- **Framework**: SvelteKit with Svelte 5
- **Styling**: CSS with responsive design
- **WebSockets**: Browser WebSocket API
- **State Management**: Svelte stores and $state

## Project Structure

```
src/
├── lib/
│   ├── components/      # Reusable UI components
│   ├── game/            # Game logic
│   │   ├── dictionary.js
│   │   ├── scoreCalculation.js
│   │   ├── tile.js
│   │   └── tilePlacement.js
│   ├── images/          # Static images
│   └── stores/          # Svelte stores
│       ├── draggingStore.svelte.js
│       ├── toast.svelte.js
│       └── userStore.svelte.js
├── routes/
    ├──(app)/
        ├── analyza-hry/
        ├── hledani-hry/
        ├── hra/
        ├── hra-pc/
        ├── seznam-her/
        ├── +layout.server.js
        ├── +layout.svelte
        ├── +page.server.js
        ├── +page.svelte
    ├── odhlasit/
    ├── prihlaseni/
    └── registrace/
```

## Key Components

### GameBoard.svelte

Interactive 15x15 Scrabble board with special tile bonus squares. Supports drag-and-drop tile placement and highlights valid moves.

### Tile.svelte

Individual letter tiles with point values. Can be dragged, placed on the board, and managed within the player's rack.

### Rack.svelte

Player's letter rack with options to shuffle, exchange, skip turn, or submit a move.

### GameInfo.svelte

Displays game information including player scores, remaining letters, and move history.

### AnalysisSidebar.svelte

Tools for analyzing games, showing possible moves, and replaying move history.

## Game Logic

### dictionary.js

Handles word extraction from placed tiles and dictionary validation.

### scoreCalculation.js

Calculates move scores based on letter values, bonus squares, and word multipliers.

### tilePlacement.js

Controls tile placement validation, including alignment, continuity, and connection to existing words.

### tile.js

Defines the Tile class with methods for managing tile state (in rack, on board, placed).

## State Management

### userStore.svelte.js

Manages user authentication state, including nickname, email, ID, and avatar.

### draggingStore.svelte.js

Tracks the state of dragged tiles, hover targets, and their positions.

### toast.svelte.js

Handles the creation and display of toast notifications for user feedback.

## Installation

1. Clone the repository
2. Install dependencies:

```bash
npm install
```

3. Set up environment variables in `.env`:

```
VITE_API_SERVER=http://localhost:8000 # https://api.skrebl.cz
VITE_WS_SERVER=ws://localhost:8000 # wss://api.skrebl.cz
VITE_RUST_SERVER=http://localhost:8080 # https://mentat.skrebl.cz
```

4. Run the development server:

```bash
npm run dev
```

Note: For local development, add this code to /odhlasit/+page.server.js:

```javascript
cookies.delete('access_token', {
	path: '/',
	httpOnly: true,
	sameSite: 'None',
	secure: true,
	domain: 'localhost'
});
```

## Project Information

Created by Michal Pavlíček, 2025, as a part of his bachelor thesis at VUT Brno, Czech Republic.

## Disclaimer

This README was generated with the help of [Claude](https://claude.ai) by Anthropic.
