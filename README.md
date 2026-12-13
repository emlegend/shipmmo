# Ship MMO Backend

Backend for a persistent, browser-based 2D ship-driving MMO. The server is written in Rust and is responsible for authoritative game state and ship movement. Players connect from a separate browser frontend; real-time communication will use WebSockets, and persistent data will be stored in PostgreSQL.

This repository contains only the backend. It does not contain the browser frontend.

## Current Status

The project is in **Phase 1 - Project Foundation**. The following foundation work is implemented:

- Rust application startup with Tokio and Axum
- A placeholder `GET /` HTTP route that returns `ship-mmo-backend is running`
- Configuration loading from environment variables or a local `.env` file
- Structured logging with tracing, controlled by `RUST_LOG`
- Typed configuration and application errors
- Unit tests for configuration, error handling, and log-filter parsing

Not implemented yet:

- PostgreSQL connection, migrations, and Docker Compose setup
- User registration, login, sessions, and authentication middleware
- Player profiles and ship management endpoints
- In-memory world, ship movement simulation, and WebSocket gameplay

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
| Docker Compose | Local PostgreSQL development environment (planned) |

See [docs/TECH_STACK.md](docs/TECH_STACK.md) for the detailed technology documentation.

## Prerequisites

Install the following tools with the stable versions available for your operating system:

- Rust stable, including Cargo
- Git
- GitHub CLI (`gh`) for GitHub authentication and repository operations

Docker Engine with the Docker Compose plugin will be required for the local PostgreSQL setup in Phase 2. It is not needed to run the current foundation server.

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

Start the backend:

```powershell
cargo run
```

The server listens on `http://127.0.0.1:3000/` by default. In another terminal, verify the placeholder route:

```powershell
Invoke-RestMethod http://127.0.0.1:3000/
```

Expected response:

```text
ship-mmo-backend is running
```

Stop the server with `Ctrl+C`.

## Configuration

Configuration is loaded from environment variables. When a local `.env` file exists, its values are loaded first; real environment variables take precedence. Empty values are treated as unset.

| Variable | Default | Purpose |
| --- | --- | --- |
| `HOST` | `127.0.0.1` | IP address the HTTP server binds to |
| `PORT` | `3000` | Port the HTTP server binds to |
| `DATABASE_URL` | `postgres://postgres:postgres@localhost:5432/ship_mmo` | PostgreSQL connection URL (loaded now; connection is implemented in Phase 2) |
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

PostgreSQL, SQLx migrations, and the local Docker Compose environment are planned for Phase 2 (tasks P012-P022). Until then, `DATABASE_URL` is only loaded and validated as configuration; no database connection is opened and no migration command is available.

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
    |-- config.rs      # Environment configuration
    |-- error.rs       # Typed application errors
    |-- logging.rs     # Tracing initialization
    `-- main.rs        # Application entry point and placeholder route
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
