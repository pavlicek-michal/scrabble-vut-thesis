import os
from fastapi import FastAPI, Depends, HTTPException, Request
from sqlalchemy import select
import uvicorn
from fastapi.middleware.cors import CORSMiddleware

""" db """
from sqlalchemy.ext.asyncio import AsyncSession
from db import Base, engine, get_db
from sqlalchemy.orm import selectinload

""" models """
from models import Game, Move, User

""" routes """
from matchmaking_routes import GameManager, matchmaking_router, active_games
from account_routes import account_router, get_current_user
from game_routes import game_router
from pc_game import pc_game_router

app = FastAPI(
    title="Skrebl Backend",
    description="Backend for the Skrebl.cz project",
    version="0.1",
)

app.add_middleware(
    CORSMiddleware,
    allow_origins=["http://localhost:5173", "https://skrebl.cz"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

app.include_router(matchmaking_router)
app.include_router(account_router)
app.include_router(game_router)
app.include_router(pc_game_router)


async def get_current_user_no_exceptions(
    request: Request, db: AsyncSession = Depends(get_db)
):
    return await get_current_user(request=request, db=db, raise_exceptions=False)


@app.get("/")
async def root(
    current_user: User = Depends(get_current_user_no_exceptions),
):
    if current_user:
        # check if user is in any active games
        is_busy = GameManager.is_player_busy(current_user.id)

        if is_busy:
            game_id = None
            print(active_games.items())
            for key, val in active_games.items():
                print(key, val)
                if str(current_user.id) in val:
                    game_id = key
            return {
                "message": "You are currently busy with a game.",
                "game_id": game_id,
            }
    return {}


@app.get("/get_moves/{game_id}")
async def get_moves(game_id: str, db: AsyncSession = Depends(get_db)):
    """Get all moves for a game."""
    # Get the game
    game_result = await db.execute(select(Game).where(Game.id == game_id))
    game = game_result.scalars().first()

    if not game:
        raise HTTPException(status_code=404, detail="Game not found")

    # Get all moves for the game
    moves_result = await db.execute(select(Move).where(Move.game_id == game_id))
    moves = moves_result.scalars().all()  # Use .all() to get all moves

    # Convert moves to a list of dictionaries for JSON response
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
            "game_id": move.game_id,
            "current_rack": move.current_rack,
        }
        for move in moves
    ]

    return {"moves": moves_list}


@app.get("/game_info/{game_id}")
async def game_info(
    game_id: str,
    db: AsyncSession = Depends(get_db),
):
    """Get game information including all moves for the current user."""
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
    rack_player1 = game.player1_rack
    rack_player2 = game.player2_rack

    return {
        "game_id": game.id,
        "player1_id": game.player1_id,
        "player2_id": game.player2_id,
        "player1_points": game.player1_points,
        "player2_points": game.player2_points,
        "player1_rack": rack_player1,
        "player2_rack": rack_player2,
        "letter_bag_remaining": len(game.letter_bag),
        "letter_bag": game.letter_bag,
    }


async def init_db():
    async with engine.begin() as conn:
        await conn.run_sync(Base.metadata.create_all)


if __name__ == "__main__":
    import asyncio

    asyncio.run(init_db())
    # enable reload on change
    uvicorn.run(
        "main:app", host="localhost", port=os.getenv("PORT", default=8000), reload=True
    )
