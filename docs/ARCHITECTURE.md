# Technical Architecture — Rust + CRDT + Web Frontend

## 1. Architectural Goal

Support a **persistent, multi-day 4X game** with a **Rust backend**, **CRDT-based state/intent sync**, and a **browser-based frontend**, while also cleanly supporting **solo real-time-with-pause** play and **turn-based tactical combat subgames**.

---

## 2. Why a Hybrid Architecture? (Authoritative Rust Sim + CRDT Sync)

Pure peer-to-peer CRDTs are a poor fit for 4X simulation math (e.g., two players spending the same alloys or simultaneously invading a planet would create invalid states on merge). Instead, we use a **Hybrid Authoritative + CRDT** design where each technology does what it is best at:

| Layer | Technology | Responsibility |
| :--- | :--- | :--- |
| **Authoritative Simulation** | Pure Rust (`sim-core`, `tactical`) | Deterministic galaxy tick loop, resource production, governor AI, fleet movement, diplomacy rules, and tactical battle resolution. Single source of truth—zero desync, cheat-resistant. |
| **CRDT Sync & Offline Layer** | Rust CRDT (`loro` or `automerge`) + WASM in browser | 1. **Player Intent Docs** (per-empire CRDT): build queues, governor policies, standing fleet orders, tech queue, alliance notes. Players can edit offline or across tabs/devices and merge cleanly.<br>2. **World State Projections** (per-player Fog-of-War CRDT): server writes authoritative tick updates into each player's CRDT doc, giving automatic delta compression, instant reconnects over multi-day games, and built-in history/replays. |
| **Transport & Persistence** | `axum` (Rust WebSocket/HTTP) + SQLite | Streams binary CRDT delta updates over WebSockets; persists snapshots + CRDT update logs to SQLite (upgradable to Postgres). |
| **Web Frontend** | TypeScript + Vite + React + HTML5 Canvas (or PixiJS) | Renders the galaxy map and 7×7 tactical grid on Canvas; renders economy, tech tree, ascension, and diplomacy panels in React, reading directly from the local WASM CRDT mirror. |

### Key Benefits for a Multi-Day Game
- **Seamless Reconnect**: Close your browser for 12 hours, reopen it, and your client exchanges a single CRDT version vector to fetch only the deltas you missed.
- **Offline Queueing**: Tweak planet build queues or governor policies on a flaky connection; CRDT merges your intent automatically when back online.
- **Co-op Empires (Bonus)**: Two players sharing an empire can edit different planets simultaneously without locking each other out.
- **Deterministic Core**: Because `sim-core` and `tactical` are pure Rust with no I/O, they can run on the server *or* be compiled to WASM for local single-player / instant client-side previews (like showing exact damage and knockback previews in tactical combat!).

---

## 3. High-Level System Diagram

```mermaid
flowchart LR
    subgraph Client["Web Browser (TS + React + Canvas)"]
        UI["React UI (Economy, Tech, Diplomacy)"]
        Canvas["2D Canvas (Galaxy Map & 7x7 Tactical Grid)"]
        ClientCRDT["Local CRDT Mirror (WASM)"]
        Preview["Tactical Preview (WASM sim)"]
        UI <--> ClientCRDT
        Canvas <--> ClientCRDT
        Canvas --> Preview
    end

    subgraph Server["Rust Backend (axum)"]
        WS["WebSocket Gateway"]
        IntentCRDT["Empire Intent CRDTs"]
        StateCRDT["Per-Player FoW State CRDTs"]
        Sim["Authoritative Galaxy Sim (sim-core)"]
        Tactical["Tactical Battle Manager (tactical)"]
        DB[("SQLite (Snapshots + Logs)")]

        WS <--> IntentCRDT
        WS <--> StateCRDT
        IntentCRDT --> Sim
        Sim --> StateCRDT
        Sim <--> Tactical
        WS <--> Tactical
        Sim --> DB
        StateCRDT --> DB
    end

    ClientCRDT <-->|"Binary CRDT Deltas (WS)"| WS
```

---

## 4. Proposed Repository Structure

```text
4xgame/
├── docs/
│   ├── GAME_DESIGN.md
│   └── ARCHITECTURE.md
├── Cargo.toml                  # Rust workspace root
├── crates/
│   ├── sim-core/               # Pure deterministic galaxy sim (economy, tech, diplomacy, AI)
│   ├── tactical/               # Pure deterministic 7x7 space & ground combat engine
│   ├── sync-crdt/              # CRDT schema & diff/apply helpers (Loro)
│   ├── wasm-client/            # Thin wasm-bindgen wrapper exposing CRDT + tactical previews to TS
│   └── server/                 # Axum HTTP/WS server, tick scheduler, SQLite persistence
└── web/
    ├── package.json
    ├── vite.config.ts
    └── src/
        ├── state/              # Local CRDT store + WebSocket sync client
        ├── galaxy/             # Galaxy map Canvas renderer & interaction
        ├── tactical/           # 7x7 tactical grid Canvas renderer & move preview
        └── ui/                 # React panels (Planets, Tech/Ascension, Diplomacy, Digest)
```

### Why `loro` for the CRDT Crate?
- Native Rust with first-class `wasm32` support and small binary deltas.
- Supports nested Maps, Lists, Movable Lists (ideal for reordering planet build queues!), and Text.
- Built-in version vectors and shallow snapshots for long-running multi-day games.
*(Automerge is a viable alternative if preferred; `sync-crdt` isolates the choice behind clean domain types.)*

---

## 5. Data Model & Sync Flows

### A. Empire Intent CRDT (Client ↔ Server, Bidirectional)
Owned by a player (or co-op team). Mutations are validated and consumed by `sim-core` on each tick:
- `planets[id].build_queue`: Movable list of queued districts/buildings.
- `planets[id].governor_policy`: Enum (`Balanced`, `Forge`, `Research`, `Extraction`, `Manual`).
- `research.active_tech` & `research.queue`: Selected tech path & ascension choices.
- `fleets[id].orders`: Target system, standing doctrine (`Aggressive`, `Defensive`, `Evade`).
- `diplomacy.proposals`: Pending treaties, war declarations, peace offers, vassal terms.

### B. World State CRDT (Server → Client, Fog-of-War Scoped)
One projection per empire so clients never receive hidden enemy intel:
- `clock`: Current game tick, date, speed/paused state.
- `systems`: Visible star systems, hyperlanes, ownership, sensor-visible fleets.
- `empire`: Current resources, income/upkeep breakdown, unlocked techs, ascension tier.
- `planets`: Full details for owned planets; intel-level summary for scouted planets.
- `diplomacy`: Active alliances, wars (with war exhaustion & goals), vassal contracts.
- `active_battles`: Metadata for any pending/live tactical subgames involving this empire.
- `digest`: Chronological log of notable events ("While You Were Away").

### C. Tactical Combat Subgame Flow
1. **Trigger**: In `sim-core`, hostile fleets meet in a system (or an invasion starts on a planet).
2. **Spawn**: `sim-core` locks the participating fleets/planet and spawns a `TacticalSession` in `tactical` with a seeded 7×7 map derived from the system/planet traits.
3. **Solo Mode**: Galaxy clock auto-pauses; player immediately enters the tactical view.
4. **Persistent Mode**: Both empires receive a `BattlePending` event.
   - If both players are online, turns resolve live (e.g., 45s–90s turn timer).
   - If one is offline, the battle supports async turns (configurable window) or resolves via **Standing Doctrine Auto-Resolve** if the timer expires.
5. **Resolution**: Each turn action is validated by the server's `tactical` engine (and previewed instantaneously on the client via WASM). When the battle ends (elimination or turn 6–8 objective score), `tactical` returns a `BattleOutcome` (surviving units, damage, system/planet control, war exhaustion delta) which `sim-core` applies atomically.

---

## 6. Build & Execution Roadmap

### Phase 1: Core Simulation & Tactical Engine (Pure Rust)
- Set up Cargo workspace (`sim-core`, `tactical`).
- Implement deterministic galaxy generation, resource tick, planet governor, tech tree, and basic diplomacy with unit tests.
- Implement the 7×7 `tactical` combat engine (grid, terrain, 3 ship classes, Move + Action, knockback/flanking, 6-turn objective scoring, AI opponent, auto-resolve) with unit tests.

### Phase 2: CRDT Sync & Rust Server
- Implement `sync-crdt` using `loro` for Empire Intent + World State projections.
- Build `server` with `axum` WebSockets, tick scheduler (supporting both pauseable real-time and slow persistent mode), and SQLite persistence.

### Phase 3: Web Frontend (Playable Vertical Slice)
- Scaffold `web/` (Vite + React + TypeScript + Canvas).
- Connect WebSocket CRDT sync.
- Build the Galaxy Map view, Planet Optimization & Governor panel, Tech/Ascension tree, Diplomacy modal, and the interactive 7×7 Tactical Combat screen.

### Phase 4: Polish & Expansion
- Add Ground Combat subgame variant (using the same `tactical` engine with ground terrain & unit classes).
- Expand Ascension paths, Vassal contract negotiations, and "While You Were Away" event digest.
