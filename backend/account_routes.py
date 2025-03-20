from datetime import timedelta
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.future import select
from fastapi import APIRouter, Depends, HTTPException, status
from fastapi.security import OAuth2PasswordBearer, OAuth2PasswordRequestForm
from sqlalchemy.orm import Session
from db import SessionLocal, Base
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
oauth2_scheme = OAuth2PasswordBearer(tokenUrl="token")


# User registration
@account_router.post("/register/")
async def register(
    email: str, nickname: str, password: str, db: AsyncSession = Depends(get_db)
):
    print(f"Registering user: {email}, {nickname}, {password}")
    result = await db.execute(
        select(User).where((User.email == email) | (User.nickname == nickname))
    )
    db_user = result.scalars().first()

    print(f"DB user found: {db_user}")

    if db_user:
        raise HTTPException(
            status_code=400, detail="Email or nickname already registered"
        )

    hashed_password = get_password_hash(password)
    new_user = User(email=email, hashed_password=hashed_password, nickname=nickname)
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
    return {"access_token": access_token, "token_type": "bearer"}


# Dependency to get the current user from the token
async def get_current_user(
    token: Annotated[str, Depends(oauth2_scheme)], db: AsyncSession = Depends(get_db)
):
    credentials_exception = HTTPException(
        status_code=status.HTTP_401_UNAUTHORIZED,
        detail="Could not validate credentials",
        headers={"WWW-Authenticate": "Bearer"},
    )
    payload = decode_access_token(token)
    email: str = payload.get("sub")
    if email is None:
        raise credentials_exception

    result = await db.execute(select(User).where(User.email == email))
    user = result.scalars().first()
    if user is None:
        raise credentials_exception
    return user


# Protected endpoint example
@account_router.get("/me/")
async def read_users_me(current_user: User = Depends(get_current_user)):
    return {"id": current_user.id, "email": current_user.email}
