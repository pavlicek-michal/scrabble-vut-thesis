from fastapi import APIRouter, Depends, HTTPException
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.future import select

from db import get_db
from models import User

router = APIRouter()


@router.get("/")
async def hello_fastapi():
    return {"message": "Hello FastAPI"}


@router.post("/users/")
async def create_user(name: str, email: str, db: AsyncSession = Depends(get_db)):
    db_user = User(name=name, email=email)
    db.add(db_user)
    await db.commit()
    await db.refresh(db_user)
    return db_user


@router.get("/users/{user_id}")
async def read_user(user_id: int, db: AsyncSession = Depends(get_db)):
    result = await db.execute(select(User).filter(User.id == user_id))
    user = result.scalars().first()
    if user is None:
        raise HTTPException(status_code=404, detail="User not found")
    return user
