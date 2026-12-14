# Ship MMO Backend

Backend for a persistent, browser-based 2D ship-driving MMO. The server is written in Rust and is responsible for authoritative game state and ship movement. Players connect from a separate browser frontend; real-time communication will use WebSockets, and persistent data will be stored in PostgreSQL.

This repository contains only the backend. It does not contain the browser frontend.

## Current Status

The project is in **Phase 2 - Database**. Implemented so far:

- Rust application startup with Tokio and Axum
- Placeholder `GET /` HTTP route returning `ship-mmo-backend is running`
- Configuration loading from environment variables or a local `.env` file
- Structured logging with tracing, controlled by `RUST_LOG`
- Typed configuration, database, and application errors
- PostgreSQL connection configuration (`PGHOST`, `PGPORT`, `PGDATABASE`, `PGUSER`, `PGPASSWORD`) with IP-address and hostname support
- Bounded SQLx connection pool created at startup (fails startup visibly if PostgreSQL is unreachable)
- `GET /health` database health check returning `{"status":"ok"}` (200) or `{"status":"unavailable"}` (503)
- Unit tests for configuration, PostgreSQL configuration, error handling, logging, and pool settings

Not implemented yet:

- Migrations and database tables (P015-P019)
- Docker Compose setup for local PostgreSQL (P021)
- User registration, login, sessions, and authentication middleware (Phase 3)
- Player profiles and ship management endpoints (Phase 4)
- In-memory world, ship movement simulation, and WebSocket gameplay (Phases 5-7)

These features are implemented one task at a time according to [TASKS.md](TASKS.md).

## Planned Features

- Server-authoritative ship movement in a shared top-down 2D world
- Fixed simulation at approximately 20 ticks per second
- Approximately 100 concurrent players
- HTTP API for authentication and player/ship management
- WebSocket communication for real-time ship state updates
- Periodic persistence of ship state, initially every 5 seconds
- Restoration of ship state after disconnects and server restarts

## Technology Stack

| Technology | Responsibility in this project |
| --- | --- |
| Rust stable | Main programming language |
| Tokio | Asynchronous runtime |
| Axum | HTTP API and WebSocket endpoints |
| PostgreSQL | Persistent player, ship, and session data |
| SQLx | PostgreSQL access and database migrations |
| Serde | Serialization and deserialization |
| Argon2 | Password hashing (planned) |
| Tracing | Structured logging and diagnostics |
| Docker Compose | Local PostgreSQL development environment (planned, P021) |

See [docs/TECH_STACK.md](docs/TECH_STACK.md) for the detailed technology documentation.

## Prerequisites

Install the following tools with the stable versions available for your operating system:

- Rust stable, including Cargo
- Git
- GitHub CLI (`gh`) for GitHub authentication and repository operations
- A reachable PostgreSQL instance (the server exits at startup if it cannot connect). Docker Engine with the Docker Compose plugin will provide one locally from P021; it is not set up yet.

Verify the Rust installation with:

```powershell
cargo --version
rustc --version
```

## Quick Start

Clone the repository and enter the backend folder:

```powershell
git clone https://github.com/emlegend/shipmmo.git
cd shipmmo
```

Create a local `.env` file from the tracked example and adjust it if needed:

```powershell
Copy-Item .env.example .env
```

On Linux or macOS, use:

```bash
cp .env.example .env
```

Make sure PostgreSQL is running and reachable with the `PG*` values from `.env` (for example on `127.0.0.1:5432`, database `ship_mmo`). The Docker Compose file that starts it locally is added in P021.

Start the backend:

```powershell
cargo run
```

The server listens on `http://127.0.0.1:3000/` by default. In another terminal, verify the placeholder route and the database health check:

```powershell
Invoke-RestMethod http://127.0.0.1:3000/
Invoke-RestMethod http://127.0.0.1:3000/health
```

Expected responses:

```text
ship-mmo-backend is running
{"status":"ok"}
```

Stop the server with `Ctrl+C`.

## Configuration

Configuration is loaded from environment variables. When a local `.env` file exists, its values are loaded first; real environment variables take precedence. Empty values are treated as unset.

| Variable | Default | Purpose |
| --- | --- | --- |
| `HOST` | `127.0.0.1` | IP address the HTTP server binds to |
| `PORT` | `3000` | Port the HTTP server binds to |
| `DATABASE_URL` | `postgres://postgres:postgres@localhost:5432/ship_mmo` | PostgreSQL connection URL (loaded for compatibility; the pool is built from the `PG*` variables below) |
| `PGHOST` | `127.0.0.1` | PostgreSQL host: IP address or hostname (for example `localhost` or a Docker service name) |
| `PGPORT` | `5432` | PostgreSQL port |
| `PGDATABASE` | `ship_mmo` | PostgreSQL database name |
| `PGUSER` | `postgres` | PostgreSQL username |
| `PGPASSWORD` | empty | PostgreSQL password (never commit a real value) |
| `RUST_LOG` | `info` | Tracing filter, for example `debug` or `ship_mmo_backend=debug,sqlx=warn` |

`.env.example` contains placeholder values only. The real `.env` file is ignored by Git and must never be committed.

## Verification

Run the standard checks before considering a change complete:

```powershell
cargo fmt --check
cargo check
cargo test
```

## Database and Migrations

PostgreSQL connection configuration (P012), the SQLx connection pool (P013), and the `GET /health` check (P014) are implemented. The server requires a reachable PostgreSQL at startup and exits with code 1 if the pool cannot be created.

Migrations and tables follow in P015-P019, and the local Docker Compose environment in P021. Until then there is no `docker-compose.yml` and no migration command. The database schema documentation is created in P020 (`docs/DATABASE.md`).

## Project Structure

```text
.
|-- .env.example       # Placeholder environment configuration
|-- AGENT.md           # Permanent project instructions
|-- Cargo.toml         # Rust package and dependencies
|-- Cargo.lock         # Locked dependency versions
|-- PROGRESS.md        # Current project state and next task
|-- README.md          # Project entry point
|-- TASKS.md           # Complete development roadmap
`-- src/
    |-- config.rs      # HTTP bind and compatibility configuration
    |-- db.rs          # SQLx PostgreSQL pool and health query (P013/P014)
    |-- error.rs       # Typed application errors
    |-- logging.rs     # Tracing initialization
    |-- pg_config.rs   # PostgreSQL connection parameters (P012)
    `-- main.rs        # Application entry point, router, routes
```

## Documentation

Project instructions and status:

- [AGENT.md](AGENT.md) - permanent architecture, coding, and task-execution rules
- [TASKS.md](TASKS.md) - complete roadmap from P001 to P097
- [PROGRESS.md](PROGRESS.md) - current phase, completed work, known issues, and next task

Detailed documentation is created gradually with the implementation:

- [docs/TECH_STACK.md](docs/TECH_STACK.md) - technology stack documentation
- [docs/PROJECT_STRUCTURE.md](docs/PROJECT_STRUCTURE.md) - directory layout and module responsibilities
- `docs/DATABASE.md`, `docs/DEVELOPMENT.md`, `docs/API.md`, `docs/WEBSOCKET_PROTOCOL.md`, `docs/ARCHITECTURE.md`, and `docs/GAME_SIMULATION.md` - planned in later phases

Always check `PROGRESS.md` for the current development status before starting work.
