from typing import Any, Dict, List, Optional, Tuple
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
        difficulty: str,
    ) -> Dict[str, Any]:
        """Handle a player's move in the game"""
        # Fetch game from database with preloaded moves
        game = await GameManager._get_game(db, game_id)
        if not game:
            return {"error": "Game not found"}

        # Verify player is part of the game
        if not GameManager._verify_player(game, current_user.id):
            return {"error": "Invalid player for this game"}

        # Process player move based on type
        if move["type"] == "play":
            return await GameManager._handle_play_move(
                move, current_user, db, game, difficulty
            )
        elif move["type"] == "pass":
            return await GameManager._handle_pass_move(
                move, current_user, db, game, difficulty
            )
        elif move["type"] == "exchange":
            return await GameManager._handle_exchange_move(
                move, current_user, db, game, difficulty
            )
        else:
            return {"error": f"Unknown move type: {move['type']}"}

    @staticmethod
    async def _get_game(db: AsyncSession, game_id: GameId):
        """Retrieve game from database with preloaded moves"""
        result = await db.execute(
            select(Game).where(Game.id == game_id).options(selectinload(Game.moves))
        )
        return result.scalars().first()

    @staticmethod
    def _verify_player(game: Game, user_id) -> bool:
        """Verify that the user is a player in this game"""
        return user_id in (game.player1_id, game.player2_id)

    @staticmethod
    def _is_player1(game: Game, user_id) -> bool:
        """Check if the user is player 1"""
        return user_id == game.player1_id

    @staticmethod
    async def _handle_play_move(
        move, current_user: User, db: AsyncSession, game: Game, difficulty: str
    ) -> Dict[str, Any]:
        """Handle a 'play' move where a player places tiles on the board"""
        is_player1 = GameManager._is_player1(game, current_user.id)

        # Extract move details
        scrabble_notation = move["scrabbleNotation"]
        word = scrabble_notation["word"]
        row = scrabble_notation["coords"]["row"]
        col = scrabble_notation["coords"]["col"]
        direction = scrabble_notation["direction"]
        points = scrabble_notation["points"]
        played_tiles = move.get("playedTiles", "")

        # Create a readable move string for logging
        move_str = f"{word} {row}{col} +{points}"
        print(f"Player {move['playerId']} played move \"{move_str}\".")

        # Create and add player's move
        player_move = Move(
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
        game.moves.append(player_move)
        db.add(player_move)

        # Update player stats and rack
        player_rack, letter_bag, new_tiles = (
            await GameManager._update_player_after_play(
                game, is_player1, points, played_tiles
            )
        )

        # Check for game over by empty rack
        game_over_result = await GameManager._check_game_over_empty_rack(
            game, is_player1, player_rack, db
        )
        if game_over_result:
            return game_over_result

        # If game continues, make opponent's move (AI)
        if is_player1:  # Only make AI move if current player is human player1
            opponent_move_result = await GameManager._make_opponent_move(
                game, move, letter_bag, player_rack, db, difficulty
            )

            # Try to commit all changes
            try:
                await db.commit()
                await db.refresh(game)
                print(f"Move recorded successfully: {move_str}")
                return {"rack": new_tiles, **opponent_move_result}
            except Exception as e:
                await db.rollback()
                print(f"Database update failed: {e}")
                return {"error": str(e)}
        else:
            # If player2 is human (not AI), just save their move
            try:
                await db.commit()
                await db.refresh(game)
                print(f"Move recorded successfully: {move_str}")
                return {"type": "move_completed", "rack": player_rack}
            except Exception as e:
                await db.rollback()
                print(f"Database update failed: {e}")
                return {"error": str(e)}

    @staticmethod
    async def _handle_pass_move(
        move, current_user: User, db: AsyncSession, game: Game, difficulty: str
    ) -> Dict[str, Any]:
        """Handle a 'pass' move where a player skips their turn"""
        is_player1 = GameManager._is_player1(game, current_user.id)

        # Create pass move record
        pass_move = Move(
            game_id=game.id,
            move_type="PASS",
            player_id=current_user.id,
            current_rack=game.player1_rack if is_player1 else game.player2_rack,
        )
        game.moves.append(pass_move)
        db.add(pass_move)

        # If player1 passes, make opponent AI move
        if is_player1:
            opponent_move_result = await GameManager._make_opponent_move(
                game, move, game.letter_bag, game.player1_rack, db, difficulty
            )

            # Commit changes
            try:
                await db.commit()
                await db.refresh(game)
                return opponent_move_result
            except Exception as e:
                await db.rollback()
                print(f"Database update failed: {e}")
                return {"error": str(e)}
        else:
            # If player2 passes, just save the move
            try:
                await db.commit()
                await db.refresh(game)
                return {"type": "move_completed"}
            except Exception as e:
                await db.rollback()
                print(f"Database update failed: {e}")
                return {"error": str(e)}

    @staticmethod
    async def _handle_exchange_move(
        move, current_user: User, db: AsyncSession, game: Game, difficulty: str
    ) -> Dict[str, Any]:
        """Handle an 'exchange' move where a player swaps tiles from their rack"""
        is_player1 = GameManager._is_player1(game, current_user.id)
        tiles_to_exchange = move.get("tilesToExchange", "")

        if not tiles_to_exchange:
            return {"error": "No tiles specified for exchange"}

        # Get player's current rack and letter bag
        player_rack = game.player1_rack if is_player1 else game.player2_rack
        letter_bag = game.letter_bag

        # Verify player has these tiles
        for letter in tiles_to_exchange:
            if letter not in player_rack:
                return {"error": f"Letter {letter} not in player's rack"}
            player_rack = player_rack.replace(letter, "", 1)

        # Exchange tiles
        temp_letter_bag = letter_bag
        temp_letter_bag += tiles_to_exchange
        # shake letter bag
        temp_letter_bag = "".join(
            sorted(temp_letter_bag, key=lambda x: uuid.uuid4().int)
        )

        # Get new tiles from bag
        new_tiles = letter_bag[: len(tiles_to_exchange)]
        letter_bag = letter_bag[len(tiles_to_exchange) :]

        # Update player's rack with new tiles
        player_rack += new_tiles

        # Update game state
        if is_player1:
            game.player1_rack = player_rack
        else:
            game.player2_rack = player_rack
        game.letter_bag = letter_bag

        # Create exchange move record
        exchange_move = Move(
            game_id=game.id,
            move_type="EXCHANGE",
            player_id=current_user.id,
            current_rack=player_rack,
        )
        game.moves.append(exchange_move)
        db.add(exchange_move)

        # If player1 exchanges, make opponent AI move
        if is_player1:
            opponent_move_result = await GameManager._make_opponent_move(
                game, move, letter_bag, player_rack, db, difficulty
            )

            # Commit changes
            try:
                await db.commit()
                await db.refresh(game)
                return {
                    **opponent_move_result,
                    "rack": new_tiles,  # Return only the new tiles received
                }
            except Exception as e:
                await db.rollback()
                print(f"Database update failed: {e}")
                return {"error": str(e)}
        else:
            # If player2 exchanges, just save the move
            try:
                await db.commit()
                await db.refresh(game)
                return {"type": "move_completed", "rack": new_tiles}
            except Exception as e:
                await db.rollback()
                print(f"Database update failed: {e}")
                return {"error": str(e)}

    @staticmethod
    async def _update_player_after_play(
        game: Game, is_player1: bool, points: int, played_tiles: str
    ) -> Tuple[str, str]:
        """Update player points and rack after playing a move"""
        # Update points
        if is_player1:
            game.player1_points += points
            player_rack = game.player1_rack
        else:
            game.player2_points += points
            player_rack = game.player2_rack

        # Update letter bag and rack
        letter_bag = game.letter_bag
        number_of_new_tiles = len(played_tiles)

        if number_of_new_tiles > len(letter_bag):
            number_of_new_tiles = len(letter_bag)

        # Get new tiles from bag
        new_tiles = letter_bag[:number_of_new_tiles]
        updated_letter_bag = letter_bag[number_of_new_tiles:]

        # Remove played tiles from rack
        for tile in played_tiles:
            letter = tile["letter"] if not tile["isJoker"] else "*"
            if letter in player_rack:
                player_rack = player_rack.replace(letter, "", 1)

        # Add new tiles to rack
        for letter in new_tiles:
            player_rack += letter

        # Update game state
        if is_player1:
            game.player1_rack = player_rack
        else:
            game.player2_rack = player_rack
        game.letter_bag = updated_letter_bag

        return player_rack, updated_letter_bag, new_tiles

    @staticmethod
    async def _check_game_over_empty_rack(
        game: Game, is_player1: bool, player_rack: str, db: AsyncSession
    ) -> Optional[Dict[str, Any]]:
        """Check if the game is over due to an empty rack"""
        if len(player_rack) == 0:
            # Player has used all tiles - game over
            gained_points = 0
            opponent_rack = game.player2_rack if is_player1 else game.player1_rack

            # Add letter values from opponent's rack to player's score
            for letter in opponent_rack:
                letter_value = LETTER_VALUES.get(letter, 0)
                if is_player1:
                    game.player1_points += letter_value
                    gained_points += letter_value
                    game.player2_points -= letter_value
                else:
                    game.player2_points += letter_value
                    gained_points += letter_value
                    game.player1_points -= letter_value

            # Determine winner
            if game.player1_points > game.player2_points:
                winner = game.player1.nickname
            elif game.player1_points < game.player2_points:
                winner = game.player2.nickname if game.player2 else "Computer"
            else:
                winner = "Draw"

            # Record game over move
            game_over_move = Move(
                game_id=game.id,
                move_type="GAME_OVER",
                points=gained_points,
                player_id=game.player1_id if is_player1 else game.player2_id,
                current_rack=player_rack,
            )
            game.moves.append(game_over_move)
            db.add(game_over_move)
            db.add(game)

            try:
                await db.commit()
                await db.refresh(game)
            except Exception as e:
                await db.rollback()
                print(f"Database update failed: {e}")
                return {"error": str(e)}

            return {
                "type": "game_over",
                "winner": winner,
                "total_points_player": game.player1_points,
                "total_points_pc": game.player2_points,
                "rack": player_rack,
            }

        return None  # Game not over

    @staticmethod
    async def _make_opponent_move(
        game: Game,
        player_move,
        letter_bag: str,
        player_rack: str,
        db: AsyncSession,
        difficulty: str,
    ) -> Dict[str, Any]:
        """Generate and process opponent (PC) move"""
        pc_rack = game.player2_rack

        # Ask Rust API to generate the most scoring move
        payload = {
            "board": player_move["board"],
            "rack": {letter: pc_rack.count(letter) for letter in set(pc_rack)},
            "num_moves": 1,
            "version": int(difficulty),
        }

        async with httpx.AsyncClient() as client:
            response = await client.post(
                "http://localhost:8080/find_moves", json=payload
            )

        result = response.json()
        valid_move = (
            result["valid_moves"][0] if result.get("valid_moves", None) else None
        )

        if not valid_move:
            # PC has to pass
            pc_move = Move(
                game_id=game.id,
                move_type="PASS",
                player_id=game.player2_id,
                current_rack=pc_rack,
            )
            game.moves.append(pc_move)
            db.add(pc_move)

            return {
                "type": "opponent_played",
                "move_type": "PASS",
            }

        # Parse valid move from AI
        is_horizontal = valid_move["direction"].lower() == "horizontal"
        row = valid_move["position"][0] if is_horizontal else valid_move["position"][1]
        col = valid_move["position"][1] if is_horizontal else valid_move["position"][0]

        # Create PC move record
        pc_move = Move(
            game_id=game.id,
            row=row,
            col=col,
            direction=valid_move["direction"],
            points=valid_move["score"],
            word=valid_move["word"],
            move_type="PLAY",
            player_id=game.player2_id,
            current_rack=pc_rack,
        )

        # Update points for PC
        game.player2_points += valid_move["score"]

        # Update PC's rack and letter bag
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

        number_of_new_tiles = len(played_tiles)
        if number_of_new_tiles > len(letter_bag):
            number_of_new_tiles = len(letter_bag)

        # Get new tiles from bag for PC
        new_tiles = letter_bag[:number_of_new_tiles]
        updated_letter_bag = letter_bag[number_of_new_tiles:]

        # Remove played tiles from PC rack
        for letter in played_tiles:
            if letter in pc_rack:
                pc_rack = pc_rack.replace(letter, "", 1)

        # Add new tiles to PC rack
        for letter in new_tiles:
            pc_rack += letter

        # Update game state
        game.player2_rack = pc_rack
        game.letter_bag = updated_letter_bag
        game.moves.append(pc_move)
        db.add(pc_move)

        # Check if PC's move ends the game
        if len(pc_rack) == 0:
            # PC has used all tiles - game over
            gained_points = 0

            # Add letter values from player's rack to PC's score
            for letter in player_rack:
                letter_value = LETTER_VALUES.get(letter, 0)
                game.player2_points += letter_value
                gained_points += letter_value
                game.player1_points -= letter_value

            # Determine winner
            if game.player1_points > game.player2_points:
                winner = game.player1.nickname
            elif game.player1_points < game.player2_points:
                winner = game.player2.nickname if game.player2 else "Computer"
            else:
                winner = "Draw"

            # Record game over move
            game_over_move = Move(
                game_id=game.id,
                move_type="GAME_OVER",
                points=gained_points,
                player_id=game.player2_id,
                current_rack=pc_rack,
            )
            game.moves.append(game_over_move)
            db.add(game_over_move)

            return {
                "type": "game_over",
                "winner": winner,
                "total_points_player": game.player1_points,
                "total_points_pc": game.player2_points,
                "word": valid_move["word"],
                "rack": letter_bag[: len(player_move.get("playedTiles", ""))],
                "row": row,
                "col": col,
                "direction": valid_move["direction"],
                "joker_positions": valid_move["joker_positions"],
                "points": valid_move["score"],
            }

        # Game continues
        return {
            "type": "opponent_played",
            "points": valid_move["score"],
            "word": valid_move["word"],
            "row": row,
            "col": col,
            "direction": valid_move["direction"],
            "joker_positions": valid_move["joker_positions"],
            "move_type": "PLAY",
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
            "AAAAAÁÁBBCCCČDDDĎEEEEEÉÉĚĚFGHHHIIIIÍÍÍJJKKKLLLMMMNNNNNŇOOOOOOÓPPPRRRŘŘSSSSŠŠTTTTŤUUUÚŮVVVVXYYÝÝZZŽ**"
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
    difficulty = body.get("difficulty")
    move = body.get("move")
    return await GameManager.handle_move(move, current_user, db, game_id, difficulty)
