"""
@file db.py
@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
@brief Database connection and session management for the Scrabble game

Skrebl.cz - Czech online Scrabble game with AI analysis
Bachelor's thesis project at VUT Brno, Faculty of Information Technology
Department of Intelligent Systems

Supervisor: Ing. Lukáš Semerád, Ph.D.
2025
"""

import os
from dotenv import load_dotenv
from sqlalchemy.ext.asyncio import create_async_engine, AsyncSession
from sqlalchemy.ext.declarative import declarative_base
from sqlalchemy.orm import sessionmaker

load_dotenv()
DATABASE_URL = os.getenv("DATABASE_URL", "sqlite+aiosqlite:///./scrabble_game.db")

engine = create_async_engine(DATABASE_URL, connect_args={"check_same_thread": False})
SessionLocal = sessionmaker(
    autocommit=False, autoflush=False, bind=engine, class_=AsyncSession
)
Base = declarative_base()


async def get_db():
    db = SessionLocal()
    try:
        yield db
    finally:
        await db.close()
