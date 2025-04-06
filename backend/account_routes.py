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


class UserRegisterBody(BaseModel):
    nickname: str
    email: str
    password: str


# User registration
@account_router.post("/register/")
async def register(user: UserRegisterBody, db: AsyncSession = Depends(get_db)):
    print(f"Registering user: {user.email}, {user.nickname}, {user.password}")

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
    print(f"New user created: {new_user}")

    return {"msg": "User registered successfully", "id": new_user.id}


# User login (returns a JWT token)
@account_router.post("/login/")
async def login(
    form_data: Annotated[OAuth2PasswordRequestForm, Depends()],
    db: AsyncSession = Depends(get_db),
):
    print(f"Logging in user: {form_data.username}, {form_data.password}")
    result = await db.execute(select(User).where(User.email == form_data.username))
    user = result.scalars().first()
    if not user or not verify_password(form_data.password, user.hashed_password):
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Incorrect email or password",
            headers={"WWW-Authenticate": "Bearer"},
        )

    access_token_expires = timedelta(minutes=ACCESS_TOKEN_EXPIRE_MINUTES)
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
        print("Token: ", token)
        payload = decode_access_token(token)  # Add your decoding function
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


# Protected endpoint example
@account_router.get("/me/")
async def read_users_me(current_user: User = Depends(get_current_user)):
    return {
        "id": current_user.id,
        "email": current_user.email,
        "nickname": current_user.nickname,
        "avatar": current_user.avatar,
    }


# TODO: delete later
@account_router.post("/default/")
async def create_default_users(db: AsyncSession = Depends(get_db)):
    """Create two default users for testing purposes."""
    default_users = [
        {
            "email": "user@example.com",
            "nickname": "OKay646",
            "password": "Play",
        },
        {
            "email": "user@example.com",
            "nickname": "Mrkevič",
            "password": "1234",
        },
    ]

    created_users = []

    for user_data in default_users:
        # Check if user already exists
        result = await db.execute(
            select(User).where(
                (User.email == user_data["email"])
                | (User.nickname == user_data["nickname"])
            )
        )
        db_user = result.scalars().first()

        if db_user:
            print(f"Default user {user_data['email']} already exists, skipping")
            created_users.append(
                {"msg": f"User {user_data['email']} already exists", "id": db_user.id}
            )
            continue

        # Create new user
        hashed_password = get_password_hash(user_data["password"])
        # random ID for the user
        user_id = str(uuid.uuid4())
        new_user = User(
            id=user_id,
            email=user_data["email"],
            hashed_password=hashed_password,
            nickname=user_data["nickname"],
        )
        db.add(new_user)

        try:
            await db.commit()
            await db.refresh(new_user)
            print(f"Default user created: {new_user.email}")
            created_users.append(
                {"msg": "User registered successfully", "id": new_user.id}
            )
        except Exception as e:
            await db.rollback()
            print(f"Failed to create user {user_data['email']}: {e}")
            created_users.append(
                {
                    "msg": f"Failed to create user {user_data['email']}: {str(e)}",
                    "id": None,
                }
            )

    return {
        "default_users": created_users,
        "message": "Default users creation process completed",
    }
