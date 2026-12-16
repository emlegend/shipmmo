# Project Progress

Current phase: Phase 2 - Database

Last completed task: P019
Current task: None - awaiting instruction
Next task: P020

## Completed

- P001 - Inspected existing repository. Legacy Schiffe Versenken files identified and kept separate from this project.
- P002 - Created initial Cargo.toml with the technology stack dependencies.
- P003 - Created minimal src/main.rs. Verified with cargo fmt --check, cargo check, and cargo test.
- P004 - Implemented basic application startup: Tokio runtime, Axum app with placeholder GET / route, graceful shutdown on Ctrl+C. Verified with cargo fmt --check, cargo check, cargo test, cargo build, and a runtime HTTP 200 check.
- P005 - Added configuration loading: Config struct in src/config.rs reads HOST, PORT, and DATABASE_URL from environment variables (optionally seeded from a local .env file via dotenvy), with defaults 127.0.0.1:3000 and a local-development database URL placeholder. Added .env.example with placeholder values. Verified with cargo fmt --check, cargo check, cargo test (5 tests passed), cargo build, and runtime checks for default port, custom PORT, and invalid PORT.
- P006 - Added basic error handling: src/error.rs defines ConfigError (InvalidHost, InvalidPort) with thiserror, preserving the previous user-facing messages; top-level AppError aggregates config and I/O errors via #[from] and implements Axum IntoResponse (HTTP 500 with a generic "Internal server error" body, full detail only on server logs). src/config.rs returns ConfigError instead of anyhow context errors; src/main.rs splits into main()/run() and exits with code 1 plus a structured ERROR log on startup failures. Verified with cargo fmt --check, cargo check, cargo test (9 tests passed), cargo build, and runtime checks (defaults return HTTP 200; invalid PORT=abc exits 1 with the identical message as P005). Also fixed the P078 self-dependency in TASKS.md (P078 -> P076).
- P007 - Added Tracing initialization: src/logging.rs initializes tracing-subscriber with an RUST_LOG env filter, falling back to "info" when unset, empty, or invalid; a local .env file is loaded first so RUST_LOG can be set there. src/main.rs initializes logging first and logs startup, shutdown, and startup failures through tracing; src/error.rs logs error detail server-side via tracing::error!. Verified with cargo fmt --check, cargo check, cargo test (12 tests passed, including 3 logging filter tests), cargo build, and runtime checks (default INFO log; RUST_LOG=warn suppresses INFO; invalid PORT=abc still exits 1 with the same message, now as a structured ERROR log). Note: that session found P007 already implemented in code but its TASKS.md/PROGRESS.md records were stale (still P006); the records were reconciled only after re-verifying the code with the full check suite.
- P008 - Created initial README.md: project description, current status limited to implemented foundation work, planned features, technology stack summary, prerequisites, quick start, configuration table, verification commands, project structure, and documentation links.
- P009 - Documented technology stack: created docs/TECH_STACK.md covering Rust, Tokio, Axum, PostgreSQL, SQLx, WebSockets, Serde, Argon2, Tracing, Docker, and Docker Compose - what each is, why it was selected, current vs. planned use, important concepts, alternatives considered - plus all supporting dependencies from Cargo.toml, a component diagram, and how components fit together. Planned items are marked as planned (Phase 2/3/7) and not described as working.
- P010 - Documented project structure: created docs/PROJECT_STRUCTURE.md describing the actual layout, root files, each src/ module (main, config, error, logging, pg_config, db) with responsibilities and public interfaces, module dependency direction (including the architecture rules), the docs/ files with their creating tasks, where new functionality belongs, and the planned layout for later phases marked by task ID.
- P011 - Created and verified .gitignore. Cargo.lock and .env.example remain tracked; target/ and local secrets files are ignored.
- P012 - Added PostgreSQL configuration: src/pg_config.rs defines PgConfig (host, port, database, user, password) reading PGHOST, PGPORT, PGDATABASE, PGUSER, and PGPASSWORD with local-development defaults; src/config.rs integrates it as Config.pg. This session also fixed a real flaw found during verification: the host previously accepted IP addresses only; it now also accepts valid hostnames such as localhost or Docker service names (for example postgres), while still rejecting invalid values. PgConfig::connection_url() percent-encodes user/password so special characters cannot corrupt the URL, and ConfigError::InvalidPgHost now carries a plain reason string. Verified with cargo fmt --check, cargo check, and cargo test.
- P013 - Implemented the SQLx connection pool: src/db.rs owns pool creation (bounded at 5 connections, 5s acquire timeout, 30s idle timeout) from PgConfig, with a DbError whose message never includes the connection URL or credentials; AppError::Database aggregates it. src/main.rs creates the pool at startup, passes it via Axum state, and closes it on shutdown; if PostgreSQL is unreachable, startup fails with exit code 1 instead of running without a database (verified at runtime with no database running).
- P014 - Added the database health check: GET /health in src/main.rs runs SELECT 1 through the pool via db::check_database and returns 200 {"status":"ok"} when PostgreSQL answers, or 503 {"status":"unavailable"} when it does not, without leaking connection details. The 200 path requires a running PostgreSQL (Docker Compose arrives in P021); the handler and query are unit-safe and compile-verified, and the startup pool failure path was runtime-verified.
- P015 - Created the initial SQLx migration skeleton (migrations/001_init.sql) to establish the migrations directory.
- P016 - Created the users table migration (migrations/002_users.sql) with id, email (unique), password_hash, created_at.
- P017 - Created the player_profiles table migration (migrations/003_player_profiles.sql) linked to users via user_id foreign key with ON DELETE CASCADE.
- P018 - Created the ships table migration (migrations/004_ships.sql) linked to player_profiles via player_profile_id foreign key with ON DELETE CASCADE, including persistent state columns pos_x, pos_y, vel_x, vel_y, rotation, created_at, updated_at.
- P019 - Created the sessions table migration (migrations/005_sessions.sql) linked to users via user_id foreign key with ON DELETE CASCADE, with token (unique) and expires_at.
- Project folder ship-mmo-backend/ created and used as the local Git repository for https://github.com/emlegend/shipmmo
- Rust stable toolchain, Git, GitHub CLI, Docker CLI, and Docker Compose plugin verified locally.

## Current state

- src/main.rs initializes tracing, loads configuration (including PgConfig), connects the PostgreSQL pool, binds the configured address, and serves GET / plus GET /health; startup errors are logged through tracing and exit with code 1.
- src/logging.rs provides RUST_LOG-based structured logging with an "info" fallback that never prevents startup.
- src/error.rs provides the typed error foundation: ConfigError (InvalidHost, InvalidPort, InvalidPgHost, InvalidPgPort), DbError for pool creation, AppError (Config, Database, Io) with automatic conversions, and an HTTP response mapping (500, generic client body, detail only in server logs).
- src/config.rs loads HOST, PORT, and DATABASE_URL with defaults and returns ConfigError on invalid values; Config.database_url is still loaded for compatibility but is no longer used to connect (the pool is built from PgConfig).
- src/pg_config.rs holds the PostgreSQL connection parameters (IPs and hostnames) and builds a percent-encoded connection URL.
- src/db.rs owns the bounded SQLx pool (max 5 connections, 5s acquire timeout, 30s idle timeout) and the SELECT 1 health query; no other module builds pools or connection URLs.
- GET / returns "ship-mmo-backend is running". GET /health returns {"status":"ok"} (200) or {"status":"unavailable"} (503).
- migrations/ contains 001_init.sql (skeleton), 002_users.sql, 003_player_profiles.sql, 004_ships.sql, 005_sessions.sql, plus a migrations/README.md describing the files.
- docs/TECH_STACK.md (P009) and docs/PROJECT_STRUCTURE.md (P010, updated in P012-P014) match the current implementation; README.md links to both.
- Not yet implemented: Docker Compose for PostgreSQL (P021), authentication (Phase 3), player/ship management (Phase 4), world/simulation/WebSockets (Phases 5-7), documentation of the database schema (P020).

## Verification for P012-P019 (this session)

- Baseline before changes: cargo fmt --check passed, cargo check passed, cargo test passed (19 tests).
- After P012 hostname fix + P013/P014 implementation: cargo fmt --check passed, cargo check passed, cargo test passed (27 tests: 5 config + 10 error + 3 logging + 7 pg_config + 2 db), cargo build passed.
- Runtime, no PostgreSQL running: exit code 1, structured ERROR log "startup failed: failed to create PostgreSQL connection pool" (no connection details leaked).
- Git: SECRETS_INSTRUCTIONS.md confirmed ignored (.gitignore:10); working tree contains only the P012-P014 changes (M .env.example, M TASKS.md, M src/config.rs, M src/error.rs, M src/main.rs, ?? src/db.rs, ?? src/pg_config.rs).
- P015-P019 were committed and pushed as commit 8d7f5f0 ("P015-P019: SQLx migrations for users, player_profiles, ships, and sessions").
- Note: cargo still reports 9 unused-dependency warnings for crates reserved for later tasks, plus 1 dead-code warning for Config.database_url (kept for compatibility). These are expected at this stage. Do not remove the dependencies.

## Known issues

- Disk space on C: is improved (about 10.5 GB free at last check) but still limited. Free more space before large builds, Docker images, or database work.
- SECRETS_INSTRUCTIONS.md is a local-only file. It is gitignored and must never be committed or pushed.
- P003-P005 were committed and pushed as commit 2b7a345 (\"P003-P005: basic startup and configuration loading\"). P006-P010 were later committed and pushed (see git log). P012-P019 are committed and pushed as commits 74693b2 and 8d7f5f0.
- TASKS.md line endings were normalized to LF by the patch tool in this session (records-only change; Git may normalize on next touch).
- The server now exits at startup when PostgreSQL is unreachable. Until P021 (Docker Compose) or a native PostgreSQL installation, `cargo run` cannot serve requests on this machine.

## Next action

Phase 2 continues with P020 - Document database schema (dependency P018, P019 satisfied). Create docs/DATABASE.md describing the schema from migrations/001-005, the ER relationship between users, player_profiles, ships, and sessions, and the migration workflow using sqlx.