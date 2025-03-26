import asyncio
from typing import Annotated, Dict, List, Set, Tuple
from fastapi import (
    APIRouter,
    Cookie,
    Query,
    WebSocket,
    WebSocketDisconnect,
    Depends,
    WebSocketException,
    status,
)
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.future import select

import uuid

from db import get_db
from models import Game, User
from account_routes import get_current_user

game_router = APIRouter()

# Type aliases for clarity
GameId = str
PlayerId = str
PlayerPair = Tuple[PlayerId, PlayerId]

active_games: Dict[GameId, PlayerPair] = {}
waiting_players: List[PlayerId] = []
connections: Dict[str, WebSocket] = {}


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
    async def handle_connection(
        websocket: WebSocket, game: Game, current_user: User, db: AsyncSession
    ):
        """Manage WebSocket connection for a player."""
        await websocket.accept()

        player1_id = game.player1_id
        player2_id = game.player2_id
        game_id = game.id
        letter_bag = game.letter_bag

        """
            Types:
                * message
                * your_turn
                * opponent_turn
                * rack_update
        """
        if player1_id == current_user.id:
            await websocket.send_json(
                {
                    "type": "your_turn",
                    "message": f"It's your turn, {current_user.nickname}.",
                }
            )
        elif player2_id == current_user.id:
            await websocket.send_json(
                {
                    "type": "opponent_turn",
                    "message": f"It's your opponent's turn, {current_user.nickname}.",
                }
            )

        try:
            while True:
                # print any incoming messages
                data = await websocket.receive_json()
                # handle incoming messages
                await WebSocketHandler.handle_incoming_message(
                    data,
                    current_user,
                    game,
                    player1_id,
                    player2_id,
                    letter_bag,
                    db,
                )
        except WebSocketDisconnect:
            print(f"Someone from game {game_id} disconnected.")
            if game_id in waiting_players:
                waiting_players.remove(game_id)

    @staticmethod
    async def handle_incoming_message(
        message: dict,
        current_user: User,
        game: Game,
        player1_id: str,
        player2_id: str,
        letter_bag: List[str],
        db: AsyncSession,
    ):
        """Handle incoming messages from players."""
        # Handle the message based on its type
        if message["type"] == "play":
            print(
                f"Player {message['playerId']} played tiles {message['playedTiles']} for {message['points']} with main_word {message['mainWord']}."
            )

            # Determine the opponent and update racks accordingly
            if current_user.id == player1_id:
                opponent_id = player2_id
            elif current_user.id == player2_id:
                opponent_id = player1_id
            else:
                return  # Invalid game state

            # Update letter bag and racks
            rack_letters = letter_bag[: len(message["playedTiles"])]
            letter_bag = letter_bag[len(message["playedTiles"]) :]

            # Update the game record in the database
            game.letter_bag = letter_bag  # Modify the ORM object

            db.add(game)
            try:
                await db.commit()  # Commit the changes
                await db.refresh(game)  # Refresh to get the latest state
            except Exception as e:
                await db.rollback()  # Roll back in case of an error
                print(f"Database update failed: {e}")

            # Notify opponent
            await connections[opponent_id].send_json(
                {
                    "type": "opponent_played",
                    "opponent_id": current_user.id,
                    "played_tiles": message["playedTiles"],
                    "points": message["points"],
                }
            )

            # Notify the current player with their new rack
            await connections[current_user.id].send_json(
                {
                    "type": "rack_update",
                    "rack": rack_letters,
                }
            )
        else:
            print("Unknown message type")


async def get_cookie_or_token(websocket: WebSocket):
    # Print all cookies from the WebSocket headers
    headers = websocket.headers
    cookie_header = headers.get("cookie", "No cookies found")
    # print all headers
    print("All headers:", headers)

    print("cookie header:", cookie_header)

    if cookie_header != "No cookies found":
        cookies = dict(pair.split("=", 1) for pair in cookie_header.split("; "))
        cookie = cookies.get("access_token")
    else:
        print("No cookies present in the request.")
        return None

    if not cookie:
        raise WebSocketException(
            code=status.WS_1008_POLICY_VIOLATION,
            reason="No session cookie provided",
        )
    return cookie


# WebSocket route
@game_router.websocket("/ws/game/{game_id}/{player_id}")
async def player_websocket_endpoint(
    websocket: WebSocket,
    game_id: str,
    player_id: str,
    db: Annotated[AsyncSession, Depends(get_db)],
):
    print(f"Player {player_id} is trying to connect to game {game_id}.")
    current_user = await db.execute(select(User).where(User.id == player_id))
    current_user = current_user.scalars().first()

    print(f"Player {current_user.nickname} is trying to connect to game {game_id}.")

    # check if user is player in the game
    game = await db.execute(select(Game).where(Game.id == game_id))
    game = game.scalars().first()

    if not game:
        raise WebSocketException(
            code=status.WS_1008_POLICY_VIOLATION,
            reason="Game not found.",
        )

    if current_user.id == game.player1_id:
        connections[game.player1_id] = websocket
    elif current_user.id == game.player2_id:
        connections[game.player2_id] = websocket
    else:
        raise WebSocketException(
            code=status.WS_1008_POLICY_VIOLATION,
            reason="You are not a player in this game.",
        )

    try:
        await WebSocketHandler.handle_connection(websocket, game, current_user, db)
    except WebSocketDisconnect:
        print(f"Player disconnected from game {game.id}")


@game_router.get("/get_game/{game_id}")
async def get_game(
    game_id: str,
    current_user: User = Depends(get_current_user),
    db: AsyncSession = Depends(get_db),
):
    print(f"player {current_user.nickname} is trying to get game {game_id} info.")

    game = await db.execute(select(Game).where(Game.id == game_id))
    game = game.scalars().first()

    rack = ""

    if current_user.id == game.player1_id:
        rack = game.player1_rack
    elif current_user.id == game.player2_id:
        rack = game.player2_rack
    else:
        raise ValueError("Player not found in the game.")

    return {
        "game_id": game.id,
        "player1_id": game.player1_id,
        "player2_id": game.player2_id,
        "rack": rack,
    }
