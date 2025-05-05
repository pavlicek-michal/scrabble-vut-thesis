"""
@file auth.py
@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
@brief Authentication and authorization utilities for Skrebl.cz

Skrebl.cz - Czech online Scrabble game with AI analysis
Bachelor's thesis project at VUT Brno, Faculty of Information Technology
Department of Intelligent Systems

Supervisor: Ing. Lukáš Semerád, Ph.D.
2025
"""

from datetime import datetime, timedelta
from typing import Optional
from dotenv import load_dotenv
from jose import JWTError, jwt
from passlib.context import CryptContext
from fastapi import HTTPException, status
import os

load_dotenv()

# Secret key for signing JWTs
# load from environment variable or use a default value for development
SECRET_KEY = os.getenv(
    "SECRET_KEY", "!b0MBaRd1N0?-_Cr0cO?d1l0/Tr41a!er0-TRALALA+TUNGTUNGTUNGTUNGSAHUR"
)
ALGORITHM = "HS256"
ACCESS_TOKEN_EXPIRE_MINUTES = (
    60 * 24 * 30 * 3
)  # Token expiration time in minutes (3 months)

# Password hashing context
pwd_context = CryptContext(schemes=["bcrypt"], deprecated="auto")


# Hash a password
def get_password_hash(password: str) -> str:
    return pwd_context.hash(password)


# Verify a password against a hash
def verify_password(plain_password: str, hashed_password: str) -> bool:
    return pwd_context.verify(plain_password, hashed_password)


# Create a JWT token
def create_access_token(data: dict, expires_delta: Optional[timedelta] = None) -> str:
    to_encode = data.copy()
    if expires_delta:
        expire = datetime.utcnow() + expires_delta
    else:
        expire = datetime.utcnow() + timedelta(minutes=15)
    to_encode.update({"exp": expire})
    encoded_jwt = jwt.encode(to_encode, SECRET_KEY, algorithm=ALGORITHM)
    return encoded_jwt


# Verify and decode a JWT token
def decode_access_token(token: str) -> dict:
    try:
        payload = jwt.decode(token, SECRET_KEY, algorithms=[ALGORITHM])
        return payload
    except JWTError:
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Could not validate credentials",
            headers={"WWW-Authenticate": "Bearer"},
        )
