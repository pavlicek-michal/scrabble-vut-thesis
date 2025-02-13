from fastapi import FastAPI, WebSocket
import uvicorn
from fastapi.middleware.cors import CORSMiddleware
import uuid

app = FastAPI()

app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

clients = []


@app.websocket("/ws")
async def websocket_endpoint(websocket: WebSocket):
    await websocket.accept()

    client_uuid = str(uuid.uuid4())
    clients.append({"ws": websocket, "uuid": client_uuid})

    while True:
        data = await websocket.receive_text()
        print(f"Message received: {data}")

        for client in clients:
            await client["ws"].send_text(f"Message from {client_uuid}: {data}")


if __name__ == "__main__":
    uvicorn.run(app, host="127.0.0.1", port=8000)
