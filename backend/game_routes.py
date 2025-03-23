import asyncio
from typing import Dict, List, Tuple
from fastapi import APIRouter, WebSocket, WebSocketDisconnect, Depends
from pydantic import BaseModel
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.future import select

import uuid

from db import get_db
from models import Game, User

game_router = APIRouter()

# Type aliases for clarity
GameId = str
PlayerId = str
PlayerPair = Tuple[PlayerId, PlayerId]

active_games: Dict[GameId, PlayerPair] = {}
waiting_players: List[PlayerId] = []
connections: Dict[PlayerId, WebSocket] = {}


class GameManager:
    @staticmethod
    def start_new_game(player1_id: PlayerId, player2_id: PlayerId) -> GameId:
        """Create a new game instance between two players."""
        game_id = str(uuid.uuid4())
        active_games[game_id] = (player1_id, player2_id)

        return game_id

    @staticmethod
    def is_player_busy(player_id: PlayerId) -> bool:
        """Check if player is already in a game or waiting queue."""
        return player_id in waiting_players or any(
            player_id in players for players in active_games.values()
        )


class WebSocketHandler:
    @staticmethod
    async def handle_connection(websocket: WebSocket, player_id: PlayerId):
        """Manage WebSocket connection for a player."""
        await websocket.accept()
        connections[player_id] = websocket

        try:
            while True:
                # Maintain connection and handle incoming messages
                await websocket.receive_text()
        except WebSocketDisconnect:
            print(f"Player {player_id} disconnected.")
            del connections[player_id]
            if player_id in waiting_players:
                waiting_players.remove(player_id)

    @staticmethod
    async def notify_player(player_id: PlayerId, message: dict) -> None:
        """Send a message to a player via WebSocket if connected."""
        if player_id in connections:
            await connections[player_id].send_json(message)


# Routes
@game_router.websocket("/ws/connect/{player_id}")
async def player_websocket_endpoint(websocket: WebSocket, player_id: PlayerId):
    """WebSocket endpoint for player connections."""
    await WebSocketHandler.handle_connection(websocket, player_id)


@game_router.get("/get_game/{game_id}/{player_id}")
async def matchmaking_endpoint(
    game_id: str, player_id: str, db: AsyncSession = Depends(get_db)
):
    """API endpoint to get a game."""
    return {"message": "Game retrieval endpoint hit."}
    player1_id, player2_id = active_games.get(game_id, (None, None))

    if player1_id and player2_id:
        # Fetch game details from the database
        result = await db.execute(select(Game).where(Game.id == game_id))
        game_details = result.scalars().first()
        return {"game": game_details}

    return {"error": "Game not found"}
