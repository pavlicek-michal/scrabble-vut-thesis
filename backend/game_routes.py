from operator import or_
from typing import Annotated, Dict, List, Tuple
from fastapi import (
    APIRouter,
    HTTPException,
    WebSocket,
    WebSocketDisconnect,
    Depends,
    WebSocketException,
    status,
)
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.future import select
from sqlalchemy.orm import selectinload

import uuid

from db import get_db
from models import Game, Move, User
from account_routes import get_current_user
from matchmaking_routes import active_games

from char_utils import LETTER_VALUES

game_router = APIRouter()

# Type aliases for clarity
GameId = str
PlayerId = str
PlayerPair = Tuple[PlayerId, PlayerId]

connections: Dict[str, WebSocket] = {}


class WebSocketHandler:
    @staticmethod
    async def handle_connection(
        websocket: WebSocket, current_user: User, db: AsyncSession, game_id: str
    ):
        """Manage WebSocket connection for a player."""

        # Accept the connection
        await websocket.accept()

        # Update the connections dictionary with the new WebSocket connection
        connections[current_user.id] = websocket

        # Get the latest game state from the database
        game = await db.execute(
            select(Game).where(Game.id == game_id).options(selectinload(Game.moves))
        )
        game = game.scalars().first()

        player1_id = game.player1_id
        player2_id = game.player2_id
        game_id = game.id
        letter_bag = game.letter_bag
        move_count = len(game.moves)

        # Send initial state based on move count and player
        if player1_id == current_user.id:
            if move_count % 2 == 0:
                await websocket.send_json(
                    {
                        "type": "your_turn",
                    }
                )
            else:
                await websocket.send_json(
                    {
                        "type": "opponent_turn",
                    }
                )
        elif player2_id == current_user.id:
            if move_count % 2 == 1:
                await websocket.send_json(
                    {
                        "type": "your_turn",
                    }
                )
            else:
                await websocket.send_json(
                    {
                        "type": "opponent_turn",
                    }
                )

        try:
            while True:
                # Handle incoming messages
                data = await websocket.receive_json()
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
            print(f"Player {current_user.nickname} from game {game_id} disconnected.")
            # Don't remove from connections dictionary here to allow reconnection
        except Exception as e:
            print(f"Error handling WebSocket connection: {e}")
        finally:
            # If the connection is lost due to an exception rather than a clean disconnect,
            # we might want to handle that differently, but for now we'll keep the reference
            # to allow reconnection attempts
            pass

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
        # Determine which player and their opponent
        is_player1 = current_user.id == player1_id
        opponent_id = player2_id if is_player1 else player1_id

        # Handle the message based on its type
        if message["type"] == "skip":
            # check if last 6 successive move have been skip or exchange
            # if yes game is over
            if await check_game_over(game, current_user, player1_id, player2_id):
                return

            # Add play to db
            new_move = Move(
                game_id=game.id,
                player_id=current_user.id,
                move_type="PASS",
                current_rack=(game.player1_rack if is_player1 else game.player2_rack),
            )
            try:
                await connections[opponent_id].send_json(
                    {
                        "type": "opponent_passed",
                        "opponent_id": current_user.id,
                    }
                )
            except Exception as e:
                print(f"Failed to send message to opponent: {e}")

            db.add(new_move)
            db.add(game)
            try:
                await db.commit()
                await db.refresh(game)  # Refresh game object to get updated state
            except Exception as e:
                await db.rollback()
                print(f"Database update failed: {e}")
                return

        elif message["type"] == "exchange":
            # check if last 6 successive move have been skip or exchange
            # if yes game is over
            if await check_game_over(game, current_user, player1_id, player2_id):
                return

            removed_letters: List[str] = message["exchangedLetters"]
            print(removed_letters)
            temp_letter_bag = game.letter_bag

            temp_letter_bag += removed_letters
            # shake letter bag
            temp_letter_bag = "".join(
                sorted(temp_letter_bag, key=lambda x: uuid.uuid4().int)
            )

            gained_letters: List[str] = temp_letter_bag[: len(removed_letters)]
            game.letter_bag = temp_letter_bag[len(removed_letters) :]

            # Add play to db
            new_move = Move(
                game_id=game.id,
                player_id=current_user.id,
                move_type="EXCHANGE",
                current_rack=(game.player1_rack if is_player1 else game.player2_rack),
            )

            # update current player racks in db
            if is_player1:
                # remove the exchanged
                for letter in removed_letters:
                    game.player1_rack = game.player1_rack.replace(letter, "", 1)

                game.player1_rack = "".join(
                    sorted(
                        game.player1_rack + "".join(gained_letters),
                        key=lambda x: uuid.uuid4().int,
                    )
                )
            else:
                # remove the exchanged
                for letter in removed_letters:
                    game.player2_rack = game.player2_rack.replace(letter, "", 1)

                game.player2_rack = "".join(
                    sorted(
                        game.player2_rack + "".join(gained_letters),
                        key=lambda x: uuid.uuid4().int,
                    )
                )

            try:
                await connections[opponent_id].send_json(
                    {
                        "type": "opponent_exchanged",
                        "opponent_id": current_user.id,
                    }
                )
            except Exception as e:
                print(f"Failed to send message to opponent: {e}")

            await connections[current_user.id].send_json(
                {
                    "type": "exchanged_letters",
                    "new_letters": gained_letters,
                }
            )

            db.add(new_move)
            db.add(game)
            try:
                await db.commit()
                await db.refresh(game)  # Refresh game object to get updated state
            except Exception as e:
                await db.rollback()
                print(f"Database update failed: {e}")
                return

        elif message["type"] == "resign":
            # remove game id from active games
            game_id = game.id
            print(f"GameId {game_id}, active games: {active_games}")
            if game_id in active_games:
                del active_games[game_id]

            # Notify both players about the resignation
            winner = (
                game.player2.nickname
                if current_user.id == player1_id
                else game.player1.nickname
            )
            player1_message = (
                f"Vzdal jsi hru. Vyhrál hráč {winner}."
                if current_user.id == player1_id
                else f"Hráč {current_user.nickname} vzdal hru. Vyhrál jsi."
            )
            player2_message = (
                f"Hráč {current_user.nickname} vzdal hru. Vyhrál jsi."
                if current_user.id == player1_id
                else f"Vzdal jsi hru. Vyhrál hráč {winner}."
            )

            await connections[player1_id].send_json(
                {
                    "type": "game_over",
                    "message": player1_message,
                    "winner": winner,
                }
            )
            await connections[player2_id].send_json(
                {
                    "type": "game_over",
                    "message": player2_message,
                    "winner": winner,
                }
            )

        elif message["type"] == "play":
            print(message)

            # Extract move details from scrabbleNotation
            scrabble_notation = message["scrabbleNotation"]
            word = scrabble_notation["word"]
            row = scrabble_notation["coords"]["row"]
            col = scrabble_notation["coords"]["col"]
            direction = scrabble_notation["direction"]
            points = scrabble_notation["points"]

            # Create a readable move string for logging
            move_str = f"{word} {row}{col} +{points}"
            print(f"Player {message['playerId']} played move \"{move_str}\".")

            # Verify player is part of the game
            player1_id = game.player1_id
            player2_id = game.player2_id

            if current_user.id not in (player1_id, player2_id):
                print("Invalid player for this game")
                return

            # Create new Move object
            new_move = Move(
                game_id=game.id,
                row=row,
                col=col,
                direction=direction,
                points=points,
                word=word,
                move_type="PLAY",
                player_id=current_user.id,
                current_rack=game.player1_rack if is_player1 else game.player2_rack,
            )

            await db.refresh(game)  # Refresh game object to get updated state

            # Update points
            if is_player1:
                game.player1_points += points
            else:
                game.player2_points += points

            # Update letter bag and racks
            played_tiles = message.get("playedTiles", "")
            number_of_new_tiles = len(played_tiles)
            letter_bag = game.letter_bag
            if len(played_tiles) > len(letter_bag):
                # Here either give the player remaining letters,
                number_of_new_tiles = len(letter_bag)

            # Update letter bag and racks
            player_rack: str = game.player1_rack if is_player1 else game.player2_rack
            print(
                f"Before move - Bag: {letter_bag}, Rack: {player_rack}, Played: {played_tiles}"
            )

            new_tiles = letter_bag[:number_of_new_tiles]
            updated_letter_bag = letter_bag[number_of_new_tiles:]

            for tile in played_tiles:
                letter = tile["letter"] if not tile["isJoker"] else "*"
                if letter in player_rack:
                    player_rack = player_rack.replace(letter, "", 1)

            for letter in new_tiles:
                player_rack += letter

            # Update the game record in the database
            game.letter_bag = updated_letter_bag
            if is_player1:
                game.player1_rack = player_rack
            else:
                game.player2_rack = player_rack

            print(
                f"After move - Bag: {game.letter_bag}, Rack: {player_rack}, New tiles: {new_tiles}"
            )

            # Add the move and update game in database
            db.add(new_move)
            db.add(game)

            try:
                await db.commit()
                await db.refresh(game)  # Refresh game object to get updated state
                print(f"Move recorded successfully: {move_str}")

                # Optionally notify opponent
                # await notify_opponent(opponent_id, game, new_move)

            except Exception as e:
                await db.rollback()
                print(f"Database update failed: {e}")
                return

            if len(player_rack) == 0:
                # remove game id from active games
                game_id = game.id
                print(f"GameId {game_id}, active games: {active_games}")
                if game_id in active_games:
                    del active_games[game_id]

                player1_points = game.player1_points
                player2_points = game.player2_points
                # add value of all letters in opponent rack to score. use LETTER_VALUES
                if is_player1:
                    for letter in game.player2_rack:
                        player1_points += LETTER_VALUES.get(letter, 0)
                        player2_points -= LETTER_VALUES.get(letter, 0)
                else:
                    for letter in game.player1_rack:
                        player2_points += LETTER_VALUES.get(letter, 0)
                        player1_points -= LETTER_VALUES.get(letter, 0)

                winner = (
                    game.player1.nickname
                    if player1_points > player2_points
                    else (
                        game.player2.nickname
                        if player1_points < player2_points
                        else "Draw"
                    )
                )

                you_message = (
                    f"Hra skončila a ty máš více bodů než tvůj soupeř."
                    if winner == current_user.nickname
                    else (
                        f"Hra skončila a ty máš méně bodů než tvůj soupeř. {winner} vyhrál."
                        if winner != "Draw"
                        else "Hra skončila remízou. Oba hráči mají stejně bodů."
                    )
                )
                opponent_message = (
                    f"Hra skončila a ty máš více bodů než tvůj soupeř."
                    if winner != current_user.nickname
                    else (
                        f"Hra skončila a ty máš méně bodů než tvůj soupeř. {winner} vyhrál."
                        if winner != "Draw"
                        else "Hra skončila remízou. Oba hráči mají stejně bodů."
                    )
                )

                try:
                    await connections[opponent_id].send_json(
                        {
                            "type": "game_over",
                            "message": opponent_message,
                            "winner": winner,
                            "total_points_player": (
                                player2_points if is_player1 else player1_points
                            ),
                            "total_points_opponent": (
                                player1_points if is_player1 else player2_points
                            ),
                        }
                    )
                except Exception as e:
                    print(f"Failed to send message to opponent: {e}")

                await connections[current_user.id].send_json(
                    {
                        "type": "game_over",
                        "message": you_message,
                        "winner": winner,
                        "total_points_player": (
                            player1_points if is_player1 else player2_points
                        ),
                        "total_points_opponent": (
                            player2_points if is_player1 else player1_points
                        ),
                    }
                )

            else:
                # Notify opponent
                try:
                    await connections[opponent_id].send_json(
                        {
                            "type": "opponent_played",
                            "opponent_id": current_user.id,
                            "played_tiles": message["playedTiles"],
                            "points": message["points"],
                            "word": word,
                            "row": row,
                            "col": col,
                            "move_type": "PLAY",
                        }
                    )
                except Exception as e:
                    print(f"Failed to send message to opponent: {e}")

                # Notify the current player with their new rack
                await connections[current_user.id].send_json(
                    {
                        "type": "rack_update",
                        "rack": new_tiles,
                    }
                )
        else:
            print("Unknown message type")


async def check_game_over(
    game: Game, current_user: User, player1_id: str, player2_id: str
) -> bool:
    # check if last 6 successive move have been skip or exchange
    # if yes game is over
    # TODO: Fix, weird behaviour
    if len(game.moves) >= 6:
        last_moves = game.moves[-6:]
        print(last_moves)
        if all(
            move.move_type in ["EXCHANGE", "PASS"]
            for move in last_moves
            if move.player_id != current_user.id
        ):
            # remove game id from active games
            game_id = game.id
            print(f"GameId {game_id}, active games: {active_games}")
            if game_id in active_games:
                del active_games[game_id]

            player1_points = game.player1_points
            player2_points = game.player2_points

            # each player's letters in rack values should be deducted from their score
            for letter in game.player1_rack:
                player1_points -= LETTER_VALUES.get(letter, 0)
            for letter in game.player2_rack:
                player2_points -= LETTER_VALUES.get(letter, 0)

            winner = (
                game.player1.nickname
                if player1_points > player2_points
                else (
                    game.player2.nickname if player1_points < player2_points else "Draw"
                )
            )

            player1_message = (
                "Hra skončila remízou. 6 po sobě jdoucích tahů bylo přeskočeno, hra proto končí a bodový zisk je stejný."
                if winner == "Draw"
                else (
                    f"6 po sobě jdoucích tahů bylo přeskočeno, hra proto končí. Vyhrál hráč {winner}."
                    if current_user.id == player1_id
                    else f"6 po sobě jdoucích tahů bylo přeskočeno, hra proto končí. Vyhrál jsi."
                )
            )
            player2_message = (
                "Hra skončila remízou. 6 po sobě jdoucích tahů bylo přeskočeno, hra proto končí a bodový zisk je stejný."
                if winner == "Draw"
                else (
                    f"6 po sobě jdoucích tahů bylo přeskočeno, hra proto končí. Vyhrál jsi."
                    if current_user.id == player1_id
                    else f"6 po sobě jdoucích tahů bylo přeskočeno, hra proto končí. Vyhrál hráč {winner}."
                )
            )

            await connections[player1_id].send_json(
                {
                    "type": "game_over",
                    "message": player1_message,
                    "winner": winner,
                    "total_points_player": max(player1_points, 0),
                    "total_points_opponent": max(player2_points, 0),
                }
            )
            await connections[player2_id].send_json(
                {
                    "type": "game_over",
                    "message": player2_message,
                    "winner": winner,
                    "total_points_player": max(player2_points, 0),
                    "total_points_opponent": max(player1_points, 0),
                }
            )
            return True
    return False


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
@game_router.websocket("/ws/game/{game_id}/{player_id}/")
async def player_websocket_endpoint(
    websocket: WebSocket,
    game_id: str,
    player_id: str,
    db: Annotated[AsyncSession, Depends(get_db)],
):
    current_user = await db.execute(select(User).where(User.id == player_id))
    current_user = current_user.scalars().first()

    print(f"Player {current_user.nickname} is trying to connect to game {game_id}.")

    # Check if the user is a player in the game
    game = await db.execute(select(Game).where(Game.id == game_id))
    game = game.scalars().first()

    if not game:
        raise WebSocketException(
            code=status.WS_1008_POLICY_VIOLATION,
            reason="Game not found.",
        )

    if current_user.id != game.player1_id and current_user.id != game.player2_id:
        raise WebSocketException(
            code=status.WS_1008_POLICY_VIOLATION,
            reason="You are not a player in this game.",
        )

    # Always handle the connection, even if there's an existing entry in connections dictionary
    # This allows for reconnection after disconnection
    try:
        await WebSocketHandler.handle_connection(websocket, current_user, db, game_id)
    except WebSocketDisconnect:
        print(f"Player {current_user.nickname} disconnected from game {game.id}")


@game_router.get("/get_game/{game_id}/")
async def get_game(
    game_id: str,
    current_user: User = Depends(get_current_user),
    db: AsyncSession = Depends(get_db),
):
    print(f"player {current_user.nickname} is trying to get game {game_id} info.")

    # Get game with moves pre-loaded
    game_result = await db.execute(
        select(Game)
        .options(selectinload(Game.moves))  # Eager load moves
        .where(Game.id == game_id)
    )
    game = game_result.scalars().first()

    if not game:
        raise HTTPException(status_code=404, detail="Game not found")

    # Determine player's rack and validate participation
    opponent_nickname = ""
    if not game.player2:
        # PC Game
        rack = game.player1_rack
    else:
        if current_user.id == game.player1_id:
            rack = game.player1_rack
            opponent_nickname = game.player2.nickname
        elif current_user.id == game.player2_id:
            rack = game.player2_rack
            opponent_nickname = game.player1.nickname
        else:
            raise HTTPException(
                status_code=403, detail="Player not authorized for this game"
            )

    # Format moves
    moves_list = [
        {
            "id": move.id,
            "row": move.row,
            "col": move.col,
            "direction": move.direction,
            "points": move.points,
            "word": move.word,
            "move_type": move.move_type,
            "player_id": move.player_id,
            "player_nickname": move.player.nickname if move.player else "",
            "current_rack": move.current_rack,
        }
        for move in game.moves
    ]

    for move in moves_list:
        # convert current rack from string to dict
        current_rack = move["current_rack"]
        if current_rack is None:
            move["current_rack"] = {}
            continue
        current_rack_dict = {}
        for letter in current_rack:
            if letter in current_rack_dict:
                current_rack_dict[letter] += 1
            else:
                current_rack_dict[letter] = 1
        move["current_rack"] = current_rack_dict

    if current_user.id == game.player1_id:
        letter_bag_sorted = sorted(game.letter_bag + game.player2_rack)
        letter_bag = " ".join(letter_bag_sorted)
    else:
        letter_bag_sorted = sorted(game.letter_bag + game.player1_rack)
        letter_bag = " ".join(letter_bag_sorted)

    player_points = (
        game.player1_points
        if current_user.id == game.player1_id
        else game.player2_points
    )
    opponent_points = (
        game.player2_points
        if current_user.id == game.player1_id
        else game.player1_points
    )

    return {
        "game_id": game.id,
        "player1_id": game.player1_id,
        "player2_id": game.player2_id,
        "player_points": player_points,
        "opponent_points": opponent_points,
        "opponent_nickname": opponent_nickname,
        "rack": rack,
        "opponent_rack": (
            game.player2_rack
            if current_user.id == game.player1_id
            else game.player1_rack
        ),
        "moves": moves_list,
        "letter_bag": letter_bag,
    }


@game_router.get("/get_user_games/")
async def get_user_games(
    current_user: User = Depends(get_current_user),
    db: AsyncSession = Depends(get_db),
):
    """Get all games for the current user."""
    print(f"player {current_user.nickname} is trying to get all games.")

    games_result = await db.execute(
        select(Game).where(
            or_(Game.player1_id == current_user.id, Game.player2_id == current_user.id)
        )
    )
    games = games_result.scalars().all()

    # Format games
    formatted_games = [
        {
            "game_id": game.id,
            "player1_id": game.player1_id,
            "player2_id": game.player2_id,
            "player1_points": game.player1_points,
            "player2_points": game.player2_points,
            "player1_nickname": game.player1.nickname if game.player1 else "",
            "player2_nickname": game.player2.nickname if game.player2 else "",
            "created_at": game.created_at.strftime("%Y-%m-%d %H:%M"),
            "moves": [
                {
                    "id": move.id,
                    "row": move.row,
                    "col": move.col,
                    "direction": move.direction,
                    "points": move.points,
                    "word": move.word,
                    "move_type": move.move_type,
                    "player_id": move.player_id,
                    "player_nickname": move.player.nickname if move.player else "",
                }
                for move in game.moves
            ],
        }
        for game in games
        if len(game.moves) >= 1
    ]

    return {"games": formatted_games}
