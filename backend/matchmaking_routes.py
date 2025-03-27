import asyncio
from typing import Dict, List, Tuple
from fastapi import APIRouter, WebSocket, WebSocketDisconnect, Depends
from pydantic import BaseModel
from sqlalchemy.ext.asyncio import AsyncSession


import uuid

from db import get_db
from models import Game, User

matchmaking_router = APIRouter()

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
        print(waiting_players)
        print(active_games)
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


import random


class MatchmakingService:
    @staticmethod
    def enqueue_player(player_id: PlayerId) -> None:
        """Add player to the matchmaking queue."""
        waiting_players.append(player_id)

    @staticmethod
    async def try_match_players(db) -> dict:
        """Attempt to match the player with an opponent."""
        if len(waiting_players) >= 2:
            print(f"Matching players: {waiting_players[0]} and {waiting_players[1]}")
            player1_id = waiting_players.pop(0)
            player2_id = waiting_players.pop(0)

            # sleep 1 second to simulate matchmaking delay
            await asyncio.sleep(1)

            game_id = GameManager.start_new_game(player1_id, player2_id)

            # Notify both players
            await WebSocketHandler.notify_player(
                player1_id,
                {"status": "matched", "game_id": game_id, "opponent_id": player2_id},
            )
            await WebSocketHandler.notify_player(
                player2_id,
                {"status": "matched", "game_id": game_id, "opponent_id": player1_id},
            )

            game = Game(
                id=game_id,
                player1_id=player1_id,
                player2_id=player2_id,
            )
            # shuffle randomly the rack
            letter_bag_list = list(
                "AAAAAÁÁBBCCCČDDDĎEEEEEÉÉĚĚFGHHHIIIIÍÍÍJJKKKLLLMMMNNNNNŇOOOOOOÓPPPRRRŘŘSSSSŠŠTTTTŤUUUÚŮVVVVXYYÝÝZZŽ"
            )
            random.shuffle(letter_bag_list)  # More idiomatic than sort with random key
            game.letter_bag = "".join(letter_bag_list)

            # Generate initial racks for both players (7 letters each)
            game.player1_rack = game.letter_bag[:7]
            game.letter_bag = game.letter_bag[7:]

            game.player2_rack = game.letter_bag[:7]
            game.letter_bag = game.letter_bag[7:]

            db.add(game)
            await db.commit()
            await db.refresh(game)

            print(
                f"Creating Game {game_id} with players {player1_id} and {player2_id}, with racks {game.player1_rack} and {game.player2_rack}."
            )

            return {"status": "matched", "game_id": game_id}

        return {"status": "waiting"}


# Routes
@matchmaking_router.websocket("/ws/connect/{player_id}")
async def player_websocket_endpoint(websocket: WebSocket, player_id: PlayerId):
    """WebSocket endpoint for player connections."""
    await WebSocketHandler.handle_connection(websocket, player_id)


# Body model for matchmaking request
class Player(BaseModel):
    id: PlayerId


@matchmaking_router.post("/matchmake")
async def matchmaking_endpoint(player: Player, db: AsyncSession = Depends(get_db)):
    """API endpoint to find or queue for a game."""
    player_id = player.id
    print(f"Matchmaking request for player: {player_id}")

    if GameManager.is_player_busy(player_id):
        print(f"Player {player_id} is already busy.")
        return {"status": "error", "message": "Player already in queue or game"}

    MatchmakingService.enqueue_player(player_id)
    return await MatchmakingService.try_match_players(db)
