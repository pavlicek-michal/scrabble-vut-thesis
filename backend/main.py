"""
@file main.py
@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
@brief Backend for Skrebl.cz - Czech online Scrabble game with AI analysis

Skrebl.cz - Czech online Scrabble game with AI analysis
Bachelor's thesis project at VUT Brno, Faculty of Information Technology
Department of Intelligent Systems

Supervisor: Ing. Lukáš Semerád, Ph.D.
2025
"""

import os
from fastapi import FastAPI, Depends, Request
import uvicorn
from fastapi.middleware.cors import CORSMiddleware

""" db """
from sqlalchemy.ext.asyncio import AsyncSession
from db import Base, engine, get_db

""" models """
from models import User

""" routes """
from matchmaking_routes import GameManager, matchmaking_router, active_games
from account_routes import account_router, get_current_user
from game_routes import game_router
from pc_game import pc_game_router

app = FastAPI(
    title="Skrebl Backend",
    description="Backend API for Czech online Scrabble game with AI analysis - Bachelor's thesis at VUT Brno.",
    version="1.0",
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
    """Wrapper for get_current_user to not raise exceptions"""
    return await get_current_user(request=request, db=db, raise_exceptions=False)


@app.get("/")
async def root(
    current_user: User = Depends(get_current_user_no_exceptions),
):
    """Root endpoint to check if the current user is busy with a game."""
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
