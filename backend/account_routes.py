"""
@file account_routes.py
@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
@brief Account routes for user registration, login, and profile management

Skrebl.cz - Czech online Scrabble game with AI analysis
Bachelor's thesis project at VUT Brno, Faculty of Information Technology
Department of Intelligent Systems

Supervisor: Ing. Lukáš Semerád, Ph.D.
2025
"""

from datetime import timedelta
import json
import uuid
from pydantic import BaseModel
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.future import select
from fastapi import APIRouter, Depends, HTTPException, Response, status
from fastapi.security import OAuth2PasswordBearer, OAuth2PasswordRequestForm
from auth import (
    get_password_hash,
    verify_password,
    create_access_token,
    decode_access_token,
    ACCESS_TOKEN_EXPIRE_MINUTES,
)
from typing import Annotated

from db import get_db
from models import User

account_router = APIRouter()

# OAuth2 scheme for token handling
oauth2_scheme = OAuth2PasswordBearer(tokenUrl="login")


# This model is used to validate the data sent in the registration request
class UserRegisterBody(BaseModel):
    nickname: str
    email: str
    password: str


@account_router.post("/register/")
async def register(user: UserRegisterBody, db: AsyncSession = Depends(get_db)):
    """
    Register a new user.

    - **nickname**: str - User's nickname (unique)
    - **email**: str - User's email (unique)
    - **password**: str - User's password

    Returns a message indicating success or failure.
    """
    # Check for email existence
    email_result = await db.execute(select(User).where(User.email == user.email))
    email_exists = email_result.scalars().first()

    if email_exists:
        raise HTTPException(status_code=400, detail="Email already registered")

    # Check for nickname existence
    nickname_result = await db.execute(
        select(User).where(User.nickname == user.nickname)
    )
    nickname_exists = nickname_result.scalars().first()

    if nickname_exists:
        raise HTTPException(status_code=400, detail="Nickname already taken")

    hashed_password = get_password_hash(user.password)

    # random ID for the user
    user_id = str(uuid.uuid4())
    new_user = User(
        id=user_id,
        email=user.email,
        hashed_password=hashed_password,
        nickname=user.nickname,
    )
    db.add(new_user)
    await db.commit()
    await db.refresh(new_user)

    return {"msg": "User registered successfully", "id": new_user.id}


@account_router.post("/login/")
async def login(
    form_data: Annotated[OAuth2PasswordRequestForm, Depends()],
    db: AsyncSession = Depends(get_db),
):
    """
    Login a user and return an access token. Uses OAuth2PasswordRequestForm.
    - **form_data**: OAuth2PasswordRequestForm - Form data containing username and password
        - **username**: str - User's email (used as username)
        - **password**: str - User's password

    Returns an access token for the user.
    """
    # Check if user exists and verify password
    result = await db.execute(select(User).where(User.email == form_data.username))
    user = result.scalars().first()
    if not user or not verify_password(form_data.password, user.hashed_password):
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Incorrect email or password",
            headers={"WWW-Authenticate": "Bearer"},
        )

    access_token_expires = timedelta(minutes=ACCESS_TOKEN_EXPIRE_MINUTES)

    # Create access token with user email as subject
    access_token = create_access_token(
        data={"sub": user.email}, expires_delta=access_token_expires
    )

    response = Response(
        content=json.dumps(
            {
                "user": {
                    "id": user.id,
                    "email": user.email,
                    "nickname": user.nickname,
                    "avatar": user.avatar,
                },
            }
        ),
        media_type="application/json",
    )
    # Set the access token in the response cookie
    # for user to be able to use it in the frontend
    response.set_cookie(
        key="access_token",
        value=access_token,
        httponly=True,
        samesite="None",
        secure=True,
        path="/",
        domain="skrebl.cz",
        max_age=ACCESS_TOKEN_EXPIRE_MINUTES * 60,
    )
    return response


# Dependency to get the current user from the token
from fastapi import Request


async def get_current_user(
    request: Request,  # Accepts HTTP request to read cookies
    db: AsyncSession = Depends(get_db),
    access_token=None,
    raise_exceptions=True,
):
    """
    Get the current user from the token.

    - **request**: Request - HTTP request to read cookies
    - **db**: AsyncSession - Database session
    - **access_token**: str - Access token
    - **raise_exceptions**: bool - Whether to raise exceptions or return None
    """
    credentials_exception = HTTPException(
        status_code=status.HTTP_401_UNAUTHORIZED,
        detail="Could not validate credentials",
        headers={"WWW-Authenticate": "Bearer"},
    )

    # Try to get token from cookies
    if request == None:
        token = access_token
    else:
        token = request.cookies.get("access_token")  # Look for the token in cookies
    if token is None:
        if raise_exceptions:
            raise credentials_exception  # No token found, reject request
        else:
            return None

    # Decode and verify JWT token
    try:
        payload = decode_access_token(token)
        email: str = payload.get("sub")
    except Exception as e:
        print("Credentials exception:", e)
        if raise_exceptions:
            raise credentials_exception
        else:
            return None

    if email is None:
        if raise_exceptions:
            raise credentials_exception
        else:
            return None

    # Get user from database
    result = await db.execute(select(User).where(User.email == email))
    user = result.scalars().first()
    if user is None:
        if raise_exceptions:
            raise credentials_exception
        else:
            return None

    return user


@account_router.get("/me/")
async def read_users_me(current_user: User = Depends(get_current_user)):
    """
    Get the current user's information. Checks if user is authenticated.

    - **current_user**: User - The current authenticated user

    Returns the user's information
    """
    return {
        "id": current_user.id,
        "email": current_user.email,
        "nickname": current_user.nickname,
        "avatar": current_user.avatar,
    }
