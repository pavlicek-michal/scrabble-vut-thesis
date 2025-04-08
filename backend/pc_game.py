from typing import Any, Dict, List, Tuple
import httpx
from fastapi import APIRouter, Body, WebSocket, WebSocketDisconnect, Depends
from pydantic import BaseModel
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.future import select
from sqlalchemy.orm import selectinload

import uuid

from account_routes import get_current_user
from db import get_db
from models import Game, Move, User

from char_utils import LETTER_VALUES

pc_game_router = APIRouter()

# Type aliases for clarity
GameId = str
PlayerId = str


class GameManager:
    @staticmethod
    async def handle_move(
        move,
        current_user: User,
        db: AsyncSession,
        game_id: GameId,
    ) -> Dict[str, str]:
        game = await db.execute(
            select(Game).where(Game.id == game_id).options(selectinload(Game.moves))
        )
        game = game.scalars().first()
        print(move)
        print(game)

        if move["type"] == "play":
            scrabble_notation = move["scrabbleNotation"]
            word = scrabble_notation["word"]
            row = scrabble_notation["coords"]["row"]
            col = scrabble_notation["coords"]["col"]
            direction = scrabble_notation["direction"]
            points = scrabble_notation["points"]

            # Create a readable move string for logging
            move_str = f"{word} {row}{col} +{points}"
            print(f"Player {move['playerId']} played move \"{move_str}\".")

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
                current_rack=game.player1_rack,
            )

            await db.refresh(game)  # Refresh game object to get updated state

            # Update points
            game.player1_points += points

            # Update letter bag and racks
            played_tiles = move.get("playedTiles", "")
            number_of_new_tiles = len(played_tiles)
            letter_bag = game.letter_bag
            if len(played_tiles) > len(letter_bag):
                # Here either give the player remaining letters,
                number_of_new_tiles = len(letter_bag)

            # Update letter bag and racks
            player_rack: str = game.player1_rack

            new_tiles = letter_bag[:number_of_new_tiles]
            updated_letter_bag = letter_bag[number_of_new_tiles:]

            for tile in played_tiles:
                letter = tile["letter"] if not tile["isJoker"] else "*"
                if letter in player_rack:
                    player_rack = player_rack.replace(letter, "", 1)

            for letter in new_tiles:
                player_rack += letter

            player_new_tiles = new_tiles

            if len(player_rack) == 0:
                # for each letter in pc_rack, add letter values to player and decrease pc score
                gained_points = 0
                for letter in game.player2_rack:
                    letter_value = LETTER_VALUES.get(letter, 0)
                    game.player1_points += letter_value
                    gained_points += letter_value
                    game.player2_points -= letter_value

                winner = (
                    game.player1.nickname
                    if game.player1_points > game.player2_points
                    else (
                        game.player2.nickname
                        if game.player1_points < game.player2_points
                        else "Draw"
                    )
                )

                # add game_over Move
                game_over_move = Move(
                    game_id=game.id,
                    move_type="GAME_OVER",
                    points=gained_points,
                    player_id=current_user.id,
                    current_rack=game.player1_rack,
                )
                game.letter_bag = updated_letter_bag
                game.player1_rack = player_rack
                # Add the move to the game
                game.moves.append(new_move)
                game.moves.append(game_over_move)

                db.add(new_move)
                db.add(game_over_move)
                db.add(game)

                try:
                    await db.commit()
                    await db.refresh(game)
                    print(f"Move recorded successfully: {move_str}")

                except Exception as e:
                    await db.rollback()
                    print(f"Database update failed: {e}")
                    return

                return {
                    "type": "game_over",
                    "winner": winner,
                    "total_points_player": game.player1_points,
                    "total_points_pc": game.player2_points,
                    "rack": player_rack,
                }

            # ---------------- PC MOVE -------------------
            pc_rack = game.player2_rack
            # Ask Rust API to generate one most scoring move
            payload = {
                "board": move["board"],
                "rack": {letter: pc_rack.count(letter) for letter in set(pc_rack)},
                "num_moves": 1,
            }

            async with httpx.AsyncClient() as client:
                response = await client.post(
                    "https://mentat.skrebl.cz/find_moves", json=payload
                )

            result = response.json()
            valid_move = result["valid_moves"][0] if result["valid_moves"] else None

            if not valid_move:
                # PC has to pass
                pc_move = Move(
                    game_id=game.id,
                    move_type="PASS",
                    player_id=game.player2_id,
                )
            else:

                pc_move = Move(
                    game_id=game.id,
                    row=(
                        valid_move["position"][0]
                        if valid_move["direction"].lower() == "horizontal"
                        else valid_move["position"][1]
                    ),
                    col=(
                        valid_move["position"][1]
                        if valid_move["direction"].lower() == "horizontal"
                        else valid_move["position"][0]
                    ),
                    direction=valid_move["direction"],
                    points=valid_move["score"],
                    word=valid_move["word"],
                    move_type="PLAY",
                    player_id=game.player2_id,
                    current_rack=game.player2_rack,
                )

                # Update points for the opponent
                game.player2_points += valid_move["score"]

                # Update letter bag and racks for the opponent
                played_word = valid_move["word"].replace(")", "")
                played_tiles = ""
                skip_next = False
                for letter in played_word:
                    if skip_next:
                        skip_next = False
                        continue
                    elif letter == "(":
                        skip_next = True
                        continue
                    elif letter.isupper():
                        played_tiles += letter
                    elif letter.islower():
                        played_tiles += "*"

                # only keep uppercase
                number_of_new_tiles = len(played_tiles)

                if len(played_tiles) > len(updated_letter_bag):
                    # Here either give the player remaining letters,
                    number_of_new_tiles = len(updated_letter_bag)
                # Update letter bag and racks
                pc_rack: str = game.player2_rack
                print(
                    f"Before move - Bag: {updated_letter_bag}, Rack: {pc_rack}, Played: {played_tiles}"
                )
                new_tiles = updated_letter_bag[:number_of_new_tiles]
                updated_letter_bag = updated_letter_bag[number_of_new_tiles:]
                for letter in played_tiles:
                    if letter in pc_rack:
                        pc_rack = pc_rack.replace(letter, "", 1)
                for letter in new_tiles:
                    pc_rack += letter
                # Update the game record in the database
                game.player2_rack = pc_rack

            game.letter_bag = updated_letter_bag
            game.player1_rack = player_rack
            # Add the move to the game
            game.moves.append(new_move)
            game.moves.append(pc_move)

            db.add(new_move)
            db.add(pc_move)

            # TODO: finish
            game_over = False

            if len(pc_rack) == 0:
                # for each letter in player_rack, add letter values to player and decrease pc score
                gained_points = 0
                for letter in player_rack:
                    letter_value = LETTER_VALUES.get(letter, 0)
                    game.player2_points += letter_value
                    game.player2_points += letter_value
                    game.player1_points -= letter_value

                winner = (
                    game.player2 and game.player2.nickname
                    if game.player1_points < game.player2_points
                    else (
                        game.player1.nickname
                        if game.player1_points > game.player2_points
                        else "Draw"
                    )
                )

                game_over_move = Move(
                    game_id=game.id,
                    move_type="GAME_OVER",
                    points=gained_points,
                    player_id=None,
                    current_rack=game.player2_rack,
                )
                game.moves.append(game_over_move)
                db.add(game_over_move)
                game_over = True

            db.add(game)

            try:
                await db.commit()
                await db.refresh(game)
                print(f"Move recorded successfully: {move_str}")

            except Exception as e:
                await db.rollback()
                print(f"Database update failed: {e}")
                return

            if game_over:
                return {
                    "type": "game_over",
                    "winner": winner,
                    "total_points_player": game.player1_points,
                    "total_points_pc": game.player2_points,
                    "word": valid_move["word"] if valid_move else "",
                    "rack": player_rack,
                    "row": (
                        valid_move["position"][0]
                        if valid_move["direction"].lower() == "horizontal"
                        else valid_move["position"][1]
                    ),
                    "col": (
                        valid_move["position"][1]
                        if valid_move["direction"].lower() == "horizontal"
                        else valid_move["position"][0]
                    ),
                    "direction": valid_move["direction"],
                    "joker_positions": valid_move["joker_positions"],
                    "points": valid_move["score"],
                }

            return {
                "type": "opponent_played",
                "points": valid_move["score"] if valid_move else 0,
                "word": valid_move["word"] if valid_move else "",
                "row": (
                    ""
                    if not valid_move
                    else (
                        valid_move["position"][0]
                        if valid_move["direction"].lower() == "horizontal"
                        else valid_move["position"][1]
                    )
                ),
                "col": (
                    ""
                    if not valid_move
                    else (
                        valid_move["position"][1]
                        if valid_move["direction"].lower() == "horizontal"
                        else valid_move["position"][0]
                    )
                ),
                "direction": valid_move["direction"] if valid_move else "",
                "joker_positions": valid_move["joker_positions"] if valid_move else [],
                "move_type": "PLAY" if valid_move else "PASS",
                "rack": player_new_tiles,
            }


import random


class MatchmakingService:
    @staticmethod
    def get_game_id() -> GameId:
        return str(uuid.uuid4())

    @staticmethod
    async def start_game(db, player1_id) -> dict:
        """Attempt to match the player with an opponent."""
        game_id = MatchmakingService.get_game_id()

        # shuffle randomly the rack
        letter_bag_list = list(
            # "AAAAAÁÁBBCCCČDDDĎEEEEEÉÉĚĚFGHHHIIIIÍÍÍJJKKKLLLMMMNNNNNŇOOOOOOÓPPPRRRŘŘSSSSŠŠTTTTŤUUUÚŮVVVVXYYÝÝZZŽ**"
            "NANANANANA"
        )
        random.shuffle(letter_bag_list)
        letter_bag_str = "".join(letter_bag_list)
        game = Game(
            id=game_id,
            player1_id=player1_id,
            player2_id=None,
        )

        # Generate initial racks for both players (7 letters each)
        game.player1_rack = letter_bag_str[:7]
        letter_bag_str = letter_bag_str[7:]
        game.player2_rack = letter_bag_str[:7]
        letter_bag_str = letter_bag_str[7:]

        game.letter_bag = letter_bag_str

        db.add(game)
        await db.commit()
        await db.refresh(game)

        return {
            "status": "matched",
            "game_id": game_id,
            "rack": game.player1_rack,
            "moves": [],
            "letter_bag": " ".join(sorted(game.letter_bag + game.player2_rack)),
        }


@pc_game_router.post("/start_pc_game/")
async def start_pc_game(
    db: AsyncSession = Depends(get_db),
    current_user: User = Depends(get_current_user),
):
    return await MatchmakingService.start_game(db, current_user.id)


@pc_game_router.post("/send_move")
async def send_move(
    db: AsyncSession = Depends(get_db),
    current_user: User = Depends(get_current_user),
    body: Dict[str, Any] = Body(...),
):
    game_id = body.get("gameId")
    move = body.get("move")
    return await GameManager.handle_move(move, current_user, db, game_id)


@pc_game_router.post("/test_rust")
async def test_rust():
    # call Rust app for best move
    """format:
    struct MoveRequest {
        board: Vec<Vec<char>>,
        rack: std::collections::HashMap<char, u8>,
    }
    """
    board = [["." for _ in range(15)] for _ in range(15)]
    board[7][7] = "A"
    payload = {
        "board": board,
        "rack": {"A": 1, "B": 1, "E": 1, "I": 1, "N": 2},
        "num_moves": 1,
    }

    async with httpx.AsyncClient() as client:
        response = await client.post(
            "https://mentat.skrebl.cz/find_moves", json=payload
        )

    result = response.json()
    return result
