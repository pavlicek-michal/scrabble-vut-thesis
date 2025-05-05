"""
@file models.py
@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
@brief Database models for the Skrebl.cz project

Skrebl.cz - Czech online Scrabble game with AI analysis
Bachelor's thesis project at VUT Brno, Faculty of Information Technology
Department of Intelligent Systems

Supervisor: Ing. Lukáš Semerád, Ph.D.
2025
"""

from sqlalchemy import Column, DateTime, Integer, String, ForeignKey, func
from sqlalchemy.orm import relationship
from db import Base


class User(Base):
    __tablename__ = "users"

    id = Column(String, primary_key=True, index=True)
    nickname = Column(String, unique=True, index=True)
    email = Column(String, unique=True, index=True)
    hashed_password = Column(String, nullable=False)
    avatar = Column(
        String,
        default="https://upload.wikimedia.org/wikipedia/commons/thumb/5/59/User-avatar.svg/2048px-User-avatar.svg.png",
    )

    moves = relationship(
        "Move", back_populates="player", cascade="all, delete-orphan", lazy="selectin"
    )


class Game(Base):
    __tablename__ = "games"

    id = Column(String, primary_key=True, index=True)
    player1_id = Column(Integer, ForeignKey("users.id"), index=True)
    player2_id = Column(Integer, ForeignKey("users.id"), index=True)

    player1_points = Column(Integer, default=0)
    player2_points = Column(Integer, default=0)

    letter_bag = Column(String, default="")  # "AABBC"..

    player1_rack = Column(String, default="")
    player2_rack = Column(String, default="")

    created_at = Column(
        DateTime(timezone=True), server_default=func.now(), nullable=False
    )
    updated_at = Column(
        DateTime(timezone=True),
        server_default=func.now(),
        onupdate=func.now(),
        nullable=False,
    )

    player1 = relationship("User", foreign_keys=[player1_id], lazy="selectin")
    player2 = relationship("User", foreign_keys=[player2_id], lazy="selectin")

    moves = relationship(
        "Move", back_populates="game", cascade="all, delete-orphan", lazy="selectin"
    )


class Move(Base):
    __tablename__ = "moves"

    id = Column(Integer, primary_key=True, index=True, autoincrement=True)
    game_id = Column(String, ForeignKey("games.id"), nullable=False, index=True)

    row = Column(Integer)
    col = Column(String)
    direction = Column(String)  # "vertical" or "horizontal"
    points = Column(Integer)
    word = Column(String)
    move_type = Column(String)  # To store PASS, EXCHANGE, RESIGN, PLAY, or GAME_OVER
    player_id = Column(
        Integer, ForeignKey("users.id")
    )  # Track which player made the move

    current_rack = Column(String)  # To store the current rack before the move

    # Relationships
    game = relationship("Game", back_populates="moves", lazy="selectin")
    player = relationship("User", back_populates="moves", lazy="selectin")
