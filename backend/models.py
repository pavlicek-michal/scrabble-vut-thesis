from sqlalchemy import Column, Integer, String, ForeignKey
from sqlalchemy.orm import relationship
from db import Base


class User(Base):
    __tablename__ = "users"

    id = Column(Integer, primary_key=True, index=True, autoincrement=True)
    nickname = Column(String, unique=True, index=True)
    email = Column(String, unique=True, index=True)
    hashed_password = Column(String, nullable=False)


class Game(Base):
    __tablename__ = "games"

    id = Column(Integer, primary_key=True, index=True, autoincrement=True)
    player1_id = Column(Integer, ForeignKey("users.id"), index=True)
    player2_id = Column(Integer, ForeignKey("users.id"), index=True)

    player1_score = Column(Integer, default=0)
    player2_score = Column(Integer, default=0)
    player1_ready = Column(Integer, default=0)
    player2_ready = Column(Integer, default=0)

    # moves = relationship("Move", back_populates="game")

    """
        A (5×), Á (2×), B (2×), C (3×), Č (1×), D (3×), Ď (1×),
        E (5×), É (2×), Ě (2×), F (1×), G (1×), H (3×), I (4×),
        Í (3×), J (2×), K (3×), L (3×), M (3×), N (5×), Ň (1×),
        O (6×), Ó (1×), P (3×), R (3×), Ř (2×), S (4×), Š (2×),
        T (4×), Ť (1×), U (3×), Ú (1×), Ů (1×), V (4×), X (1×),
        Y (2×), Ý (2×), Z (2×), Ž (1×)
    """
    letter_bag = Column(
        String,
        default="AAAAAÁÁBBCCCČDDDĎEEEEEÉÉĚĚFGHHHIIIIÍÍÍJJKKKLLLMMMNNNNNŇOOOOOOÓPPPRRRŘŘSSSSŠŠTTTTŤUUUÚŮVVVVXYYÝÝZZŽ",
    )

    player1 = relationship("User", foreign_keys=[player1_id])
    player2 = relationship("User", foreign_keys=[player2_id])


class Move(Base):
    __tablename__ = "moves"

    id = Column(Integer, primary_key=True, index=True, autoincrement=True)
    game_id = Column(Integer, ForeignKey("games.id"), index=True)
    player_id = Column(Integer, ForeignKey("users.id"), index=True)

    word_played = Column(String)
    rack_tiles_received = Column(String)
    rack_tiles_exchanged = Column(String)

    # either Place, Exchange, Pass, Skip or Resign
    move_type = Column(String)

    # game = relationship("Game", back_populates="moves")
    # player = relationship("User", back_populates="moves")
