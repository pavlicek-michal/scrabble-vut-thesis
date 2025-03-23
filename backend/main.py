from fastapi import FastAPI, WebSocket, Depends, HTTPException
import uvicorn
from fastapi.middleware.cors import CORSMiddleware

""" websocket """
import uuid

""" db """
from sqlalchemy.ext.asyncio import create_async_engine, AsyncSession
from sqlalchemy.ext.declarative import declarative_base
from sqlalchemy.orm import sessionmaker
from db import Base, engine, get_db

""" models """
from models import User

""" routes """
from matchmaking_routes import matchmaking_router
from account_routes import account_router
from game_routes import game_router

app = FastAPI(
    title="Skrebl Backend",
    description="Backend for the Skrebl.cz project",
    version="0.1",
)

app.add_middleware(
    CORSMiddleware,
    allow_origins=["http://localhost:5173"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

app.include_router(matchmaking_router)
app.include_router(account_router)
app.include_router(game_router)

clients = []


@app.websocket("/ws")
async def websocket_endpoint(websocket: WebSocket):
    await websocket.accept()

    client_uuid = str(uuid.uuid4())
    client = {"ws": websocket, "uuid": client_uuid}
    clients.append(client)

    try:
        while True:
            data = await websocket.receive_text()
            print(f"Message received: {data}")

            for c in clients:
                await c["ws"].send_text(f"Message from {client_uuid}: {data}")

    except Exception as e:
        print(f"Client {client_uuid} disconnected")
        clients.remove(client)


async def init_db():
    async with engine.begin() as conn:
        await conn.run_sync(Base.metadata.create_all)


if __name__ == "__main__":
    import asyncio

    asyncio.run(init_db())
    # enable reload on change
    uvicorn.run("main:app", host="localhost", port=8000, reload=True)
