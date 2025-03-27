from sqlalchemy import Column, Integer, String, ForeignKey
from sqlalchemy.orm import relationship
from db import Base


class User(Base):
    __tablename__ = "users"

    id = Column(Integer, primary_key=True, index=True, autoincrement=True)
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

    """
        A (5×), Á (2×), B (2×), C (3×), Č (1×), D (3×), Ď (1×),
        E (5×), É (2×), Ě (2×), F (1×), G (1×), H (3×), I (4×),
        Í (3×), J (2×), K (3×), L (3×), M (3×), N (5×), Ň (1×),
        O (6×), Ó (1×), P (3×), R (3×), Ř (2×), S (4×), Š (2×),
        T (4×), Ť (1×), U (3×), Ú (1×), Ů (1×), V (4×), X (1×),
        Y (2×), Ý (2×), Z (2×), Ž (1×)
    """
    letter_bag = Column(String)

    player1_rack = Column(String, default="")
    player2_rack = Column(String, default="")

    player1 = relationship("User", foreign_keys=[player1_id], lazy="selectin")
    player2 = relationship("User", foreign_keys=[player2_id], lazy="selectin")

    moves = relationship(
        "Move", back_populates="game", cascade="all, delete-orphan", lazy="selectin"
    )


class Move(Base):
    __tablename__ = "moves"

    id = Column(Integer, primary_key=True, index=True, autoincrement=True)
    game_id = Column(String, ForeignKey("games.id"), nullable=False, index=True)

    row = Column(Integer)  # Row coordinate
    col = Column(
        String
    )  # Column coordinate (keeping as string since your example uses 'H')
    direction = Column(String)  # "vertical" or "horizontal"
    points = Column(Integer)
    word = Column(String)
    move_type = Column(String)  # To store PASS, EXCHANGE, RESIGN, or PLAY
    player_id = Column(
        Integer, ForeignKey("users.id")
    )  # Track which player made the move

    # Relationships
    game = relationship("Game", back_populates="moves", lazy="selectin")
    player = relationship("User", lazy="selectin")
