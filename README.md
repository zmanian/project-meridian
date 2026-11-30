# Project Meridian

A Stellaris-inspired 4X grand strategy game built with an **authoritative Rust simulation**, **Loro CRDT state & intent sync**, and a **React + TypeScript + Canvas web frontend**.

## Design Docs
- [Game Design Document](docs/GAME_DESIGN.md)
- [Technical Architecture](docs/ARCHITECTURE.md)

## Running Locally

### 1. Start the Rust + CRDT Server
```bash
cargo run -p server
```
The server starts on `http://127.0.0.1:3001` (WebSocket at `ws://127.0.0.1:3001/ws`) and persists Loro CRDT snapshots to `meridian.db`.

### 2. Start the Web Frontend
```bash
cd web
npm install
npm run dev
```
Open `http://localhost:5173` in your browser.

## Running Tests
```bash
cargo test
```
