# Project Structure

This document describes the directory layout of the ship MMO backend, what each file and module is responsible for, and where new functionality belongs. It matches the actual repository as of P014 (Phase 2, Database). Planned files from later tasks are listed separately and marked with their task IDs so they are not mistaken for existing code.

For status, see [PROGRESS.md](../PROGRESS.md). For the full roadmap, see [TASKS.md](../TASKS.md).

## Current layout

```text
ship-mmo-backend/
|-- .env.example          # Placeholder environment configuration (tracked)
|-- .gitignore            # Ignores target/, .env, logs, local secrets file
|-- AGENT.md              # Permanent project instructions (primary source)
|-- Cargo.lock            # Locked dependency versions (tracked)
|-- Cargo.toml            # Package definition and dependencies
|-- PROGRESS.md           # Current project state and next task
|-- README.md             # Project entry point and quick start
|-- TASKS.md              # Complete roadmap, P001-P097
|-- docs/
|   |-- PROJECT_STRUCTURE.md  # This file (P010, updated P012-P014)
|   `-- TECH_STACK.md         # Technology documentation (P009)
|-- migrations/           # Created in Phase 2 (P015); does not exist yet
`-- src/
    |-- config.rs         # HTTP bind configuration (P005)
    |-- db.rs             # SQLx pool and health query (P013/P014)
    |-- error.rs          # Typed errors (P006)
    |-- logging.rs        # Tracing initialization (P007)
    |-- pg_config.rs      # PostgreSQL connection parameters (P012)
    `-- main.rs           # Entry point, router, routes (P003/P004)
```

Local-only files (present on a developer machine, never committed):

- `.env` - real environment values, copied from `.env.example` (gitignored).
- `SECRETS_INSTRUCTIONS.md` - local GitHub/secrets handling notes (gitignored; see `AGENT.md`).
- `target/` - Cargo build artifacts (gitignored).

## Root files

| File | Responsibility |
| --- | --- |
| `Cargo.toml` | Package metadata and dependency declarations, including versions and features. Every major dependency must be justified in [TECH_STACK.md](TECH_STACK.md). |
| `Cargo.lock` | Exact resolved dependency versions. Tracked so builds are reproducible. |
| `.env.example` | Tracked template with placeholder values for `HOST`, `PORT`, `DATABASE_URL`, all `PG*` variables, and `RUST_LOG`. Never put real secrets here. |
| `.gitignore` | Rust/Docker ignore rules. Must keep `Cargo.lock`, documentation, migrations, and `.env.example` tracked while excluding `target/`, `.env`, and local secrets files. |
| `README.md` | Concise entry point: status, prerequisites, quick start, configuration, verification. Detailed topics link to `docs/`. |
| `AGENT.md` | Permanent instructions: architecture rules, coding standards, development rules, task execution procedure. Read before every task. |
| `TASKS.md` | Complete roadmap. Every task has an ID, description, acceptance criteria, dependencies, and status. Tasks are never removed. |
| `PROGRESS.md` | Working memory between sessions: current phase, last/current/next task, known issues, next action. Updated after every task. |

## Source modules (`src/`)

The backend is a modular monolith. Modules are declared in `src/main.rs` with `mod` statements; there is currently a single binary crate (no library target), which keeps the implementation simple. Later phases may split responsibilities into `src/` submodules following the same pattern.

### `main.rs` - entry point and HTTP wiring

Responsibility:

- Initializes tracing first, so every later message (including startup failures) is structured.
- Loads configuration, creates the PostgreSQL pool, and builds the Axum `Router` with the pool as state.
- Binds the configured address, serves requests, closes the pool, and shuts down gracefully on Ctrl+C.
- Exits with code 1 and logs the error when startup fails (for example when PostgreSQL is unreachable).

Public interface: the process entry point `main` and the internal `run` function returning the shared `Result` type. HTTP handlers live in this wiring layer: `root_handler` (`GET /`, placeholder) and `health_handler` (`GET /health`, P014). Handlers must not contain simulation or SQL logic: the health handler only calls `db::check_database`.

Routes today:

| Route | Handler | Behavior |
| --- | --- | --- |
| `GET /` | `root_handler` | Returns `ship-mmo-backend is running` |
| `GET /health` | `health_handler` | `200 {"status":"ok"}` or `503 {"status":"unavailable"}` depending on the `SELECT 1` result |

### `config.rs` - HTTP bind configuration

Responsibility:

- Reads `HOST`, `PORT`, and `DATABASE_URL` from environment variables, optionally seeded from a local `.env` file.
- Applies defaults that preserve the original `127.0.0.1:3000` behavior; empty values count as unset.
- Parses and validates values, returning `ConfigError` on invalid input.
- Also loads the PostgreSQL parameters via `PgConfig::from_env` and exposes them as `Config.pg` (P012).

Public interface: `Config` struct with `bind_addr`, `database_url`, and `pg`, plus the `DEFAULT_HOST`, `DEFAULT_PORT`, and `DEFAULT_DATABASE_URL` constants. `database_url` is kept for compatibility and is not used to connect; the pool is built from `pg` (P013).

### `pg_config.rs` - PostgreSQL connection parameters

Responsibility:

- Reads `PGHOST`, `PGPORT`, `PGDATABASE`, `PGUSER`, and `PGPASSWORD` from environment variables with local-development defaults.
- Validates the host as an IP address or a syntactically valid hostname (for example `localhost` or a Docker Compose service name such as `postgres`) and the port as a `u16`; invalid values return `ConfigError::InvalidPgHost` / `InvalidPgPort`.
- Builds the connection URL with the user and password percent-encoded, so passwords containing `@`, `:`, or `/` cannot corrupt the URL.

Public interface: `PgConfig` struct (`host`, `port`, `database`, `user`, `password`), `PgConfig::from_env`, `PgConfig::from_parts`, `PgConfig::connection_url`, and the `DEFAULT_*` constants. SECURITY: `connection_url()` contains the password — never log it.

### `db.rs` - SQLx pool and database queries

Responsibility:

- Owns all SQLx pool setup: `create_pool` builds a bounded `PgPool` (max 5 connections, 5 s acquire timeout, 30 s idle timeout) from `PgConfig` and wraps failures in `DbError` without leaking the connection URL or credentials.
- Owns the `SELECT 1` health query (`check_database`, P014) and returns a boolean; concrete errors are logged server-side only.
- Receives no Axum types, so the module stays independent of the HTTP layer.

Public interface: `DbError`, `db::Result<T>`, `create_pool`, `check_database`, `pool_options`, and the `MAX_CONNECTIONS` / `ACQUIRE_TIMEOUT` / `IDLE_TIMEOUT` constants.

### `error.rs` - typed errors

Responsibility:

- Defines `ConfigError` with `thiserror` (invalid `HOST`/`PORT`/`PGHOST`/`PGPORT`), preserving user-facing messages.
- Defines the top-level `AppError` aggregating config, database, and I/O errors via `#[from]`.
- Maps errors to HTTP responses: full detail is logged on the server via tracing; clients receive a generic `500 Internal server error` body.

Public interface: `ConfigError`, `AppError`, the `Result<T>` alias, and `AppError::status_code`. Later tasks add variants (auth, validation) with their own status codes.

### `logging.rs` - tracing initialization

Responsibility:

- Initializes the global `tracing-subscriber` with an `RUST_LOG` env filter.
- Falls back to the `info` default when `RUST_LOG` is unset, empty, or invalid, so startup always logs and a bad value never prevents the server from starting.
- Loads a local `.env` file first so `RUST_LOG` can also be set there.

Public interface: `init_tracing()` (called once, first thing in `main`) and `DEFAULT_LOG_FILTER`.

## Module dependencies

Current dependency direction (arrows mean "depends on"):

```mermaid
flowchart TD
    Main["main.rs<br/>entry point, router"] --> Config["config.rs"]
    Main --> Logging["logging.rs"]
    Main --> Error["error.rs"]
    Main --> Db["db.rs"]
    Config --> PgConfig["pg_config.rs"]
    Config --> Error
    PgConfig --> Error
    Db --> PgConfig
    Db --> Error
    Error -->|"Axum IntoResponse"| Axum["Axum (crate)"]
    Db -->|"sqlx::PgPool"| Sqlx["SQLx (crate)"]
    Logging --> Tracing["tracing-subscriber (crate)"]
```

Rules that keep this clean as the project grows:

- Movement and world modules must not depend on Axum or SQLx (spec architecture rules), so simulation logic stays testable without HTTP or a database.
- WebSocket handlers call simulation/world interfaces; they never implement physics themselves.
- Database queries live in the `db`/persistence layer, separated from HTTP handlers: handlers receive the pool through Axum state and call `db` functions, they do not write SQL.
- The simulation must not block on database operations; persistence runs as its own task.

## Documentation (`docs/`)

Each file is created by its own task and kept synchronized with the implementation that exists at that time:

| File | Topic | Task |
| --- | --- | --- |
| `docs/TECH_STACK.md` | Technologies, rationale, usage | P009 - exists |
| `docs/PROJECT_STRUCTURE.md` | This file | P010 - exists |
| `docs/DATABASE.md` | Schema, ER diagram, migrations, SQLx workflow | P020 |
| `docs/ARCHITECTURE.md` | Overall architecture, module responsibilities, data flow | P092 (world parts P053) |
| `docs/DEVELOPMENT.md` | Setup, running, testing, debugging guide | P022, completed P092 |
| `docs/API.md` | REST endpoints, examples, errors | P033/P044, completed P091 |
| `docs/WEBSOCKET_PROTOCOL.md` | Client/server messages, versions, auth | P079 |
| `docs/GAME_SIMULATION.md` | Ticks, movement formulas, world, persistence | P053/P065, persistence P087 |
| `docs/NETWORKING.md` | REST/WebSocket lifecycle and connection handling | Phase 7 docs (P079) |

Files that do not exist yet are planned only; this document does not describe them as implemented.

## Where new functionality belongs

| New feature | Put it in | Notes |
| --- | --- | --- |
| New HTTP endpoint | Handler in the relevant feature module, route registered in `main.rs` wiring | Handler validates input and delegates; no SQL or physics in handlers |
| Database query | `src/db.rs` or the persistence/repository module for that entity | SQLx code separated from HTTP handlers |
| Schema change | New file in `migrations/` (Phase 2) | Never edit an already-applied migration |
| Game physics/movement | Simulation/world modules | Must not import Axum or SQLx |
| WebSocket message types | Networking module (Phase 7) | Serde structs; protocol documented in `docs/WEBSOCKET_PROTOCOL.md` |
| New configuration value | `src/config.rs` or `src/pg_config.rs` (database values) + `.env.example` + README table | With a default and documentation |
| New error case | Variant in `src/error.rs` (or the owning module) with status mapping | Clients never receive internal details |
| Documentation | Matching file under `docs/` | Update in the same task as the code change |

## Planned layout (future phases)

The following locations are created by their own tasks; listing them here records intent without claiming they exist:

```text
migrations/                 # P015-P019: users, profiles, ships, sessions
src/
|-- auth/                   # P023+: hashing, sessions, middleware
|-- db/                     # P013 exists as src/db.rs; repositories may follow
|-- players/                # P034+: profiles
|-- ships/                  # P036+: models and logic
|-- world/                  # P045+: in-memory world and runtime state
|-- simulation/             # P054+: movement input, physics, tick loop
|-- networking/             # P066+: WebSocket module and messages
`-- persistence/            # P080+: snapshots and recovery
tests/                      # Integration tests (P026, P032, P043, ...)
docker-compose.yml          # P021: local PostgreSQL
Dockerfile                  # Finalization (P095)
```

Exact module names may be adjusted by the task that creates them; if they differ, update this document in that same task.
