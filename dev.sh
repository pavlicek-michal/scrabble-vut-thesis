#!/usr/bin/env bash
# Runs the game for development: backend (:8000) and frontend with live reload (:5173).
# DICTIONARY=mentat/plus.txt ./dev.sh uses a different dictionary. Stop with Ctrl+C.
set -euo pipefail
cd "$(dirname "$0")"

for port in 8000 5173; do
	if lsof -nP -iTCP:$port -sTCP:LISTEN >/dev/null 2>&1; then
		echo "Port $port is already in use." >&2
		exit 1
	fi
done

(cd frontend && npm install --no-audit --no-fund --silent)
cargo build --release

trap 'trap - EXIT; kill $(jobs -p) 2>/dev/null; wait' EXIT
trap 'exit 130' INT TERM

RUST_LOG=${RUST_LOG:-info} ./target/release/slovosled &
backend=$!
(cd frontend && exec ./node_modules/.bin/vite dev --port 5173 --strictPort) &

echo "Loading the dictionary..."
until curl -s -o /dev/null http://127.0.0.1:8000/; do
	kill -0 $backend 2>/dev/null || exit 1
	sleep 0.3
done
echo "Ready: http://localhost:5173"
wait
