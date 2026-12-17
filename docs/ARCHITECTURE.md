# Architecture Overview

`ship-mmo-backend` is a modular monolithic Rust backend for a persistent 2D ship-driving MMO.

## Module Responsibilities

- `src/config.rs`, `src/pg_config.rs`: Environment configuration loading.
- `src/logging.rs`: Structured `tracing` initialization.
- `src/error.rs`: Typed application errors.
- `src/db.rs`: Bounded SQLx PostgreSQL connection pool and `/health` check.
- `src/auth/`: Argon2 password hashing, registration, login, session tokens, Bearer extractor.
- `src/players/`: Player profile retrieval (`GET /players/me`).
- `src/ships/`: Persistent ship CRUD and ownership validation (`/ships`).
- `src/world/`: In-memory `DashMap` world state, 2D coordinates, and 20 Hz ship movement simulation (zero Axum or PostgreSQL dependencies).
- `src/websocket/`: `/ws` upgrade, session auth, input handling, and 20 Hz nearby-ship state broadcast.
- `src/persistence/`: Ship state snapshots every 5 seconds, disconnect persistence, and startup recovery.

## Architectural Rules

1. Movement calculations (`src/world/`) do not depend on Axum or PostgreSQL.
2. WebSocket handlers (`src/websocket/`) do not contain game simulation logic.
3. Active game state lives in memory (`WorldState`); PostgreSQL stores persistent data.
4. Simulation runs at 20 Hz (`50 ms` ticks) without being blocked by database I/O.
