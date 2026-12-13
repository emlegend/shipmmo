# Technology Stack

This document explains the technologies used by the ship MMO backend, why each one was selected, and where it is used in the current code. It reflects the actual implementation at the end of Phase 1 (Project Foundation). Components that are planned for later phases are marked as such and are not described as already working.

For the development rules and architecture constraints that govern these choices, see [AGENT.md](../AGENT.md). For project status, see [PROGRESS.md](../PROGRESS.md).

## Overview

The backend is a modular monolithic Rust application. It will serve HTTP requests for authentication and player/ship management, run a server-authoritative 20 Hz simulation for a shared 2D world, exchange real-time updates with browser clients over WebSockets, and store persistent data in PostgreSQL.

```mermaid
flowchart LR
    Client["Browser frontend<br/>(separate project)"]
    Backend["Rust backend<br/>(this repository)"]
    subgraph Backend["Rust backend (Tokio + Axum)"]
        Http["HTTP handlers<br/>auth, players, ships"]
        Ws["WebSocket handlers<br/>transport only"]
        Sim["Simulation<br/>movement, ticks at ~20 Hz"]
        World["In-memory world state"]
        Persist["Persistence<br/>periodic snapshots"]
    end
    Db[("PostgreSQL<br/>via SQLx")]

    Client -->|"HTTPS / REST"| Http
    Client <-->|"WebSocket messages"| Ws
    Ws -->|"movement inputs"| Sim
    Sim --> World
    Sim -->|"state updates"| Ws
    Http --> World
    Persist -->|"read / write snapshots"| World
    Persist -->|"SQLx queries"| Db
    Http -->|"SQLx queries"| Db
```

Key idea: gameplay state that changes every tick lives in server memory. PostgreSQL stores durable data (users, profiles, ships, sessions) and periodic snapshots of ship state. The simulation never waits for database work.

## Rust

- **What it is:** A statically typed, memory-safe systems programming language with no garbage collector. It compiles to a single native executable.
- **Used for:** The entire backend - HTTP server, WebSocket transport, simulation, and database access code.
- **Why selected:** Performance for a 20 Hz simulation with about 100 concurrent players, strong compile-time error checking (helpful for developers with limited Rust experience), and a mature async ecosystem.
- **Current use:** `src/main.rs`, `src/config.rs`, `src/error.rs`, `src/logging.rs`; see [docs/PROJECT_STRUCTURE.md](PROJECT_STRUCTURE.md).
- **Important concepts:** Ownership and borrowing enforce memory safety at compile time. The `?` operator propagates errors. `cargo fmt`, `cargo check`, and `cargo test` are the standard verification commands (see [VERIFICATION](#verification-of-this-project)).
- **Alternatives considered:** Languages with runtimes (for example Node.js or Go) would also work, but Rust was specified for this project and gives a single deployable binary with predictable performance.

## Tokio

- **What it is:** An asynchronous runtime for Rust. It schedules concurrent tasks on a thread pool without blocking threads while waiting for I/O.
- **Used for:** Running the server, accepting network connections, and (in later phases) the fixed-interval simulation loop and background persistence tasks.
- **Why selected:** It is the standard runtime for Axum and SQLx; the whole stack is designed around it.
- **Current use:** `#[tokio::main]` in `src/main.rs` starts the runtime; `tokio::signal::ctrl_c()` provides graceful shutdown; `tokio::net::TcpListener` binds the server socket.
- **Important concepts:** Tasks are cooperative - a task that blocks the thread blocks other tasks. Database and network work is always `await`ed so the simulation stays responsive. Runtime requirement per spec: simulation ticks must not be blocked by database operations.
- **Alternatives considered:** Other async runtimes exist, but Tokio is what Axum and SQLx assume.

## Axum

- **What it is:** A web framework for HTTP services and WebSockets, built on Tokio and Tower.
- **Used for:** The HTTP API (authentication, player and ship management) and the WebSocket endpoint. Handlers stay thin: they parse and validate requests, then delegate to business logic modules.
- **Why selected:** It is the framework specified for this project, integrates cleanly with Tokio, and makes routes and extractors easy to read for new Rust developers.
- **Current use:** `Router` with a placeholder `GET /` route in `src/main.rs` (P004). The `IntoResponse` conversion for `AppError` (HTTP 500 with a generic client message) also comes from Axum (P006), implemented in `src/error.rs`.
- **Important concepts:** Routes map paths and methods to handler functions. Extractors (for example `Json<T>`, path parameters) parse requests before handler code runs. Handlers must not contain simulation logic (architecture rule, Phase 7).
- **Alternatives considered:** Other Rust web frameworks (for example Rocket or Actix Web) were not chosen because Axum/Tokio is the specified stack.

## PostgreSQL

- **What it is:** A mature open-source relational database.
- **Used for (planned, Phase 2):** Persistent users, player profiles, ships, and authentication sessions, plus periodic ship-state snapshots.
- **Why selected:** Relational integrity (foreign keys, unique constraints) for account and ship ownership data, and transactional safety for snapshots.
- **Current use:** Not yet. `DATABASE_URL` is loaded by `src/config.rs` (P005) but no connection is opened; that is P012/P013. See the roadmap in [TASKS.md](../TASKS.md).
- **Important concepts:** Tables, primary/foreign keys, and indexes keep ownership rules enforceable in the database, not only in code. Migrations evolve the schema in versioned steps.

## SQLx

- **What it is:** A Rust SQL toolkit that provides an async connection pool and compile-time-checked queries, plus migration support.
- **Used for (planned, Phase 2):** All database access and schema migrations.
- **Why selected:** Compile-time query checking catches SQL errors early; the pool fits the Tokio runtime; migrations are part of the same tool.
- **Current use:** Declared in `Cargo.toml` with `postgres`, `runtime-tokio-rustls`, and `migrate` features, but not used yet (this produces an unused-dependency warning, which is expected until P013). See [docs/DATABASE.md](DATABASE.md) (planned, P020).
- **Important concepts:** A pool reuses a bounded set of connections instead of opening one per request. Migrations run in order and are recorded in the database. Queries live outside HTTP handlers where practical (architecture rule).
- **Alternatives considered:** Other query builders/ORMs exist, but SQLx is the specified choice.

## WebSockets

- **What it is:** A protocol that upgrades an HTTP connection into a persistent, bidirectional message channel between browser and server.
- **Used for (planned, Phase 7):** Real-time gameplay: clients send movement inputs, the server broadcasts authoritative ship states at tick rate.
- **Why selected:** Persistent connections avoid polling. A short-lived HTTP request per movement update would be too slow and wasteful at 20 ticks per second.
- **Current use:** None yet. Axum provides the WebSocket support; the module and endpoint are P066/P067.
- **Important concepts:** The server remains authoritative - clients send inputs and render the states the server broadcasts; they never decide their own authoritative position. See [docs/WEBSOCKET_PROTOCOL.md](WEBSOCKET_PROTOCOL.md) (planned, P079) and [docs/NETWORKING.md](NETWORKING.md).

## Serde

- **What it is:** Rust's standard serialization framework. Types opt in with `derive(Serialize)` / `derive(Deserialize)` and convert to and from formats such as JSON.
- **Used for (planned):** REST request/response bodies, WebSocket message formats, and ship state snapshots.
- **Why selected:** It is the default choice in the Rust ecosystem and pairs directly with Axum's JSON extractor.
- **Current use:** Declared in `Cargo.toml` (`serde` with `derive`, plus `serde_json`) but not used yet; first real use is expected with ship models (P036) and message types (P069/P070).
- **Important concepts:** Serialization converts a struct to bytes/text; deserialization converts back. Deriving is declarative - the compiler generates the conversion code.
- **Alternatives considered:** None; Serde is effectively standard for Rust APIs.

## Argon2

- **What it is:** A modern password-hashing algorithm designed to be expensive to brute-force (memory- and time-hard).
- **Used for (planned, Phase 3):** Hashing registration passwords and verifying them at login. Plaintext passwords are never stored.
- **Why selected:** It is the current recommended choice for password storage and is named in the specification.
- **Current use:** Declared in `Cargo.toml`, not used yet (P023).
- **Important concepts:** Hashing is one-way. Login re-hashes the candidate password with the parameters stored alongside the hash and compares results. Salt (random data per password) prevents identical passwords from producing identical hashes.
- **Alternatives considered:** Older hashes (MD5, SHA-1, unsalted SHA-2) are unsuitable for passwords because they are fast to brute-force.

## Tracing

- **What it is:** A framework for structured logging and diagnostics. Code emits events (`info!`, `error!`, ...) with fields; a subscriber decides where they go and at which verbosity.
- **Used for:** Startup, shutdown, and error logging throughout the server. The `RUST_LOG` environment variable controls verbosity (P007).
- **Why selected:** Structured, filterable logs that work well with async code and are easy to search. It lets developers turn SQLx or Axum logs up or down without code changes.
- **Current use:** `tracing` + `tracing-subscriber` initialized in `src/logging.rs`; used in `src/main.rs` (listening/shutdown messages, startup failure) and `src/error.rs` (error detail logged server-side only).
- **Important concepts:** The default filter when `RUST_LOG` is unset, empty, or invalid is `info`. Example: `RUST_LOG=ship_mmo_backend=debug,sqlx=warn`.
- **Alternatives considered:** `println!` debugging does not scale and cannot be filtered; Tracing replaces it.

## Docker

- **What it is:** A tool for running isolated, reproducible application containers.
- **Used for (planned, Phase 2):** Running a local PostgreSQL instance with identical settings for every developer, without installing a database server on each machine.
- **Why selected:** It removes "works on my machine" database setup differences and is part of the specified local development environment.
- **Current use:** Docker CLI and the Compose plugin are installed locally, but no container definition exists yet (P021).
- **Important concepts:** An image is the immutable template; a container is a running instance. Volumes keep database data across restarts.
- **Alternatives considered:** Installing PostgreSQL directly is possible, but Docker Compose gives every developer the same setup from one file.

## Docker Compose

- **What it is:** A tool that defines and runs multi-container local setups from a single YAML file.
- **Used for (planned, Phase 2):** Starting PostgreSQL (and, at the end, verifying the full Docker-based startup, P095).
- **Why selected:** One command (`docker compose up`) prepares the database; configuration lives in version control.
- **Current use:** Not yet; `docker-compose.yml` is P021. This project uses the Docker CLI (not Docker Desktop).
- **Important concepts:** Services, ports, environment variables, and named volumes are declared in the file. See [docs/DEVELOPMENT.md](DEVELOPMENT.md) (planned, P092) for setup steps once P021/P022 exist.

## Supporting dependencies

`Cargo.toml` declares a few extra crates for later tasks. All are stable and widely used; none is used yet unless noted:

| Crate | Purpose (planned use) | Current status |
| --- | --- | --- |
| `tower` 0.4 | Middleware composition under Axum (for example authentication, P030) | Unused yet |
| `futures` 0.3 | Async utilities for streams and joining tasks | Unused yet |
| `rand` 0.8 | Randomness for salts and session tokens | Unused yet |
| `sha2` 0.10 | SHA-256 hashing, for example session token storage | Unused yet |
| `base64` 0.22 | Encoding tokens for transport | Unused yet |
| `uuid` 1 (v4) | User, profile, and ship identifiers | Unused yet |
| `anyhow` 1 | Flexible error handling in application startup code | Unused yet (typed errors in `src/error.rs` are preferred) |
| `thiserror` 2 | Declaring typed error enums | **In use** (`src/error.rs`, P006) |
| `parking_lot` 0.12 | Fast mutexes for shared world state | Unused yet (Phase 5) |
| `dashmap` 5 | Concurrent map for in-memory world storage | Unused yet (Phase 5) |
| `chrono` 0.4 | Timestamps for database records | Unused yet (Phase 2) |
| `dotenvy` 0.15 | Loading a local `.env` file at startup | **In use** (`src/config.rs`, `src/logging.rs`) |
| `regex` 1 | Input validation helpers where needed | Unused yet |
| `hmac` 0.12 | HMAC signatures where needed | Unused yet |
| `sha1` 0.10 | Reserved; only if a later task justifies it | Unused yet |

Unused-dependency warnings for the reserved crates are expected until their tasks begin. Do not remove them just to silence warnings.

## How the components fit together

Request lifecycle today (Phase 1):

1. `main` initializes tracing first (`src/logging.rs`), so even startup failures are structured logs filtered by `RUST_LOG`.
2. `Config::from_env()` (`src/config.rs`) reads `HOST`, `PORT`, and `DATABASE_URL`, loading a local `.env` file first when present. Invalid values return `ConfigError` (P005/P006).
3. Tokio binds the configured address and serves the Axum router; `GET /` returns the placeholder text. Ctrl+C triggers graceful shutdown.

Planned lifecycle (later phases):

1. HTTP handlers authenticate requests and call business-logic modules; database access goes through SQLx repositories, never ad-hoc queries inside handlers.
2. WebSocket handlers only transport messages: they authenticate the connection, forward movement inputs to the simulation, and send broadcast states back.
3. The simulation module (independent of Axum and PostgreSQL) advances ship physics at about 20 Hz and updates the in-memory world.
4. A persistence task snapshots world state to PostgreSQL every 5 seconds and on disconnect, without blocking the tick loop.

## Verification of this project

After any change, run the standard checks from the project root:

```powershell
cargo fmt --check
cargo check
cargo test
```

See [DEVELOPMENT.md](DEVELOPMENT.md) (planned, P092) for full local setup instructions once Phase 2 adds the database.
