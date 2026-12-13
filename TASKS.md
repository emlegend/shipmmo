# Project Tasks

Complete development roadmap for the Browser-Based 2D Ship Driving MMO Rust backend.
Organized into development phases. Each task has a unique ID, title, description, acceptance criteria, dependencies on other tasks, and status.

Status values: Not started, Completed, [~] In progress, [!] Blocked.

---

## Phase 1 – Project Foundation

- [ ] P001 – Inspect existing repository
  - Description: Inspect repository structure, identify existing files, dependencies, and documentation.
  - Acceptance criteria: Existing files identified; missing components documented.
  - Dependencies: None.
  - Status: Completed.

- [ ] P002 – Create initial Cargo.toml
  - Description: Define Rust package and project dependencies per technology stack.
  - Acceptance criteria: Cargo.toml exists with required dependencies listed.
  - Dependencies: None.
  - Status: Completed.

- [ ] P003 – Create minimal main.rs
  - Description: Add a minimal Rust entry point that compiles.
  - Acceptance criteria: src/main.rs exists; `cargo check` passes.
  - Dependencies: P002.
  - Status: Not started.

- [ ] P004 – Implement basic application startup
  - Description: Build main.rs entry point that initializes logging and runs the Axum app.
  - Acceptance criteria: Application starts without error and can be stopped cleanly.
  - Dependencies: P003.
  - Status: Not started.

- [ ] P005 – Add configuration loading
  - Description: Load configuration (bind address, database URL) from environment variables.
  - Acceptance criteria: Config struct reads env vars with sensible defaults.
  - Dependencies: P004.
  - Status: Not started.

- [ ] P006 – Add basic error handling
  - Description: Define application error types and conversion from library errors.
  - Acceptance criteria: Error enum defined; `cargo check` passes.
  - Dependencies: P004.
  - Status: Not started.

- [ ] P007 – Add Tracing initialization
  - Description: Initialize structured logging via tracing-subscriber.
  - Acceptance criteria: Logs emitted on startup; `cargo check` passes.
  - Dependencies: P005.
  - Status: Not started.

- [ ] P008 – Create initial README
  - Description: Add root README with project name, description, features, setup.
  - Acceptance criteria: README.md exists at project root.
  - Dependencies: None.
  - Status: Not started.

- [ ] P009 – Document technology stack
  - Description: Create docs/TECH_STACK.md explaining each dependency.
  - Acceptance criteria: docs/TECH_STACK.md covers all major stack items.
  - Dependencies: P008.
  - Status: Not started.

- [ ] P010 – Document project structure
  - Description: Create docs/PROJECT_STRUCTURE.md explaining directory layout.
  - Acceptance criteria: docs/PROJECT_STRUCTURE.md exists and matches actual layout.
  - Dependencies: P008.
  - Status: Not started.

- [ ] P011 – Create and verify .gitignore
  - Description: Add .gitignore with Rust and Docker conventions.
  - Acceptance criteria: .gitignore exists; Cargo.lock and docs remain tracked.
  - Dependencies: P002.
  - Status: Completed.

## Phase 2 – Database

- [ ] P012 – Add PostgreSQL configuration
  - Description: Define database connection configuration (host, port, database, user, password).
  - Acceptance criteria: Database config reads from environment variables.
  - Dependencies: P005.
  - Status: Not started.

- [ ] P013 – Implement SQLx connection pool
  - Description: Create and manage a sqlx::PgPool connection pool.
  - Acceptance criteria: Pool initialization compiles; connection to PostgreSQL succeeds when DB available.
  - Dependencies: P012.
  - Status: Not started.

- [ ] P014 – Add database health check
  - Description: Implement a simple health check query against PostgreSQL.
  - Acceptance criteria: `/health` or equivalent returns OK when database reachable.
  - Dependencies: P013.
  - Status: Not started.

- [ ] P015 – Create first SQLx migration
  - Description: Set up migrations directory and first migration skeleton.
  - Acceptance criteria: migrations/ directory exists with migration files.
  - Dependencies: P013.
  - Status: Not started.

- [ ] P016 – Add users table
  - Description: Create users table migration for authentication.
  - Acceptance criteria: Migration creates users table with id, email, password_hash, created_at.
  - Dependencies: P015.
  - Status: Not started.

- [ ] P017 – Add player profiles table
  - Description: Create player profiles table migration.
  - Acceptance Criteria: Migration creates player_profiles table linked to users.
  - Dependencies: P016.
  - Status: Not started.

- [ ] P018 – Add ships table
  - Description: Create ships table migration.
  - Acceptance criteria: Migration creates ships table linked to player profiles.
  - Dependencies: P017.
  - Status: Not started.

- [ ] P019 – Add sessions table
  - Description: Create sessions table migration for authentication sessions.
  - Acceptance criteria: Migration creates sessions table linked to users.
  - Dependencies: P016.
  - Status: Not started.

- [ ] P020 – Document database schema
  - Description: Create docs/DATABASE.md with schema, ER diagram, migration workflow.
  - Acceptance criteria: docs/DATABASE.md exists and reflects schema.
  - Dependencies: P018, P019.
  - Status: Not started.

- [ ] P021 – Add Docker Compose for PostgreSQL
  - Description: Add docker-compose.yml to run PostgreSQL locally.
  - Acceptance criteria: docker-compose.yml exists; `docker compose up` starts PostgreSQL.
  - Dependencies: P012.
  - Status: Not started.

- [ ] P022 – Document local database setup
  - Description: Document how to start and configure PostgreSQL locally.
  - Acceptance criteria: docs/DEVELOPMENT.md includes database setup steps.
  - Dependencies: P021.
  - Status: Not started.

## Phase 3 – Authentication

- [ ] P023 – Implement Argon2 password hashing
  - Description: Implement password hashing and verification utilities using Argon2.
  - Acceptance criteria: Hash and verify functions exist and work correctly.
  - Dependencies: P013.
  - Status: Not started.

- [ ] P024 – Implement registration logic
  - Description: Implement user registration business logic (create user, hash password).
  - Acceptance criteria: New users can be registered with unique email; duplicate email rejected.
  - Dependencies: P023.
  - Status: Not started.

- [ ] P025 – Add registration endpoint
  - Description: Add HTTP POST /auth/register endpoint.
  - Acceptance criteria: Endpoint returns 201 on success, 400 on duplicate email.
  - Dependencies: P024.
  - Status: Not started.

- [ ] P026 – Test registration
  - Description: Write unit/integration tests for registration endpoint.
  - Acceptance criteria: Tests pass; `cargo test` passes for registration.
  - Dependencies: P025.
  - Status: Not started.

- [ ] P027 – Implement login logic
  - Description: Implement login business logic (verify password, create session).
  - Acceptance criteria: Valid credentials return session token; invalid rejected.
  - Dependencies: P023.
  - Status: Not started.

- [ ] P028 – Add login endpoint
  - Description: Add HTTP POST /auth/login endpoint.
  - Acceptance criteria: Endpoint returns session token on valid credentials.
  - Dependencies: P027.
  - Status: Not started.

- [ ] P029 – Implement session creation
  - Description: Implement session token generation and storage.
  - Acceptance criteria: Session tokens are unique and stored in database.
  - Dependencies: P027.
  - Status: Not started.

- [ ] P030 – Implement authentication middleware
  - Description: Add middleware to validate session tokens on protected routes.
  - Acceptance criteria: Protected routes reject missing/invalid tokens with 401.
  - Dependencies: P029.
  - Status: Not started.

- [ ] P031 – Implement logout
  - Description: Implement session invalidation on logout.
  - Acceptance criteria: POST /auth/logout invalidates session.
  - Dependencies: P029.
  - Status: Not started.

- [ ] P032 – Test authentication
  - Description: Write tests for registration, login, logout, and middleware.
  - Acceptance criteria: All authentication tests pass.
  - Dependencies: P031.
  - Status: Not started.

- [ ] P033 – Document authentication
  - Description: Create docs/API.md authentication section and docs/WEBSOCKET_PROTOCOL.md auth section.
  - Acceptance criteria: Authentication documented in API.md.
  - Dependencies: P032.
  - Status: Not started.

## Phase 4 – Player and Ship Management

- [ ] P034 – Implement player profile retrieval
  - Description: Implement logic to retrieve authenticated user's player profile.
  - Acceptance criteria: Authenticated request returns player profile.
  - Dependencies: P030.
  - Status: Not started.

- [ ] P035 – Add player profile endpoint
  - Description: Add HTTP GET /players/me endpoint.
  - Acceptance criteria: Endpoint returns player profile JSON.
  - Dependencies: P034.
  - Status: Not started.

- [ ] P036 – Implement ship data models
  - Description: Define Rust structs for ship state (position, velocity, rotation, type).
  - Acceptance criteria: Ship structs defined with Serde derives; compile cleanly.
  - Dependencies: P017.
  - Status: Not started.

- [ ] P037 – Implement ship creation
  - Description: Implement ship creation business logic linked to player.
  - Acceptance criteria: New ship created and persisted with default state.
  - Dependencies: P036.
  - Status: Not started.

- [ ] P038 – Add ship creation endpoint
  - Description: Add HTTP POST /ships endpoint.
  - Acceptance criteria: Endpoint creates ship and returns ship data.
  - Dependencies: P037.
  - Status: Not started.

- [ ] P039 – Implement ship ownership validation
  - Description: Validate that a ship belongs to the requesting player.
  - Acceptance criteria: Players cannot access ships owned by others.
  - Dependencies: P037.
  - Status: Not started.

- [ ] P040 – Implement ship listing
  - Description: Implement listing all ships owned by the authenticated player.
  - Acceptance criteria: GET /ships returns owned ships.
  - Dependencies: P039.
  - Status: Not started.

- [ ] P041 – Implement ship detail retrieval
  - Description: Implement retrieval of a single ship by ID with ownership check.
  - Acceptance criteria: GET /ships/:id returns ship if owned, 404/403 otherwise.
  - Dependencies: P039.
  - Status: Not started.

- [ ] P042 – Implement ship updates
  - Description: Implement updating ship metadata (name, type) with ownership validation.
  - Acceptance criteria: PATCH /ships/:id updates owned ship only.
  - Dependencies: P039.
  - Status: Not started.

- [ ] P043 – Test ship management
  - Description: Write tests for ship creation, listing, detail, updates, ownership.
  - Acceptance criteria: All ship management tests pass.
  - Dependencies: P042.
  - Status: Not started.

- [ ] P044 – Document ship management
  - Description: Document ship endpoints in docs/API.md.
  - Acceptance criteria: Ship endpoints documented with examples.
  - Dependencies: P043.
  - Status: Not started.

## Phase 5 – World Foundation

- [ ] P045 – Create world module
  - Description: Create `world` module for in-memory world state.
  - Acceptance criteria: `world` module exists and compiles.
  - Dependencies: P036.
  - Status: Not started.

- [ ] P046 – Define world coordinates
  - Description: Define 2D coordinate types (x, y f64) for world positions.
  - Acceptance criteria: Coordinate type defined with basic arithmetic.
  - Dependencies: P045.
  - Status: Not started.

- [ ] P047 – Define runtime ship state
  - Description: Define in-memory ship state separate from persistent ship model.
  - Acceptance criteria: Runtime ship state struct includes position, velocity, rotation.
  - Dependencies: P046.
  - Status: Not started.

- [ ] P048 – Implement in-memory world storage
  - Description: Implement thread-safe in-memory storage for world entities (DashMap).
  - Acceptance criteria: World storage supports insert, get, remove operations.
  - Dependencies: P047.
  - Status: Not started.

- [ ] P049 – Implement adding ships to the world
  - Description: Implement adding a ship entity to the world.
  - Acceptance criteria: Ship can be added and retrieved by ID.
  - Dependencies: P048.
  - Status: Not started.

- [ ] P050 – Implement removing ships from the world
  - Description: Implement removing a ship entity from the world.
  - Acceptance criteria: Removed ship no longer retrievable.
  - Dependencies: P048.
  - Status: Not started.

- [ ] P051 – Implement retrieving ship state
  - Description: Implement retrieving current runtime state of a ship.
  - Acceptance criteria: Returns ship state or not found.
  - Dependencies: P048.
  - Status: Not started.

- [ ] P052 – Add world unit tests
  - Description: Write unit tests for world storage operations.
  - Acceptance criteria: World tests pass; `cargo test` passes.
  - Dependencies: P051.
  - Status: Not started.

- [ ] P053 – Document world architecture
  - Description: Create docs/GAME_SIMULATION.md world architecture section.
  - Acceptance criteria: World architecture documented.
  - Dependencies: P052.
  - Status: Not started.

## Phase 6 – Ship Movement

- [ ] P054 – Define movement input structures
  - Description: Define client movement input types (thrust, brake, turn left/right).
  - Acceptance criteria: Movement input structs defined with Serde derives.
  - Dependencies: P047.
  - Status: Not started.

- [ ] P055 – Define ship movement parameters
  - Description: Define ship-specific movement parameters (accel, max speed, turn rate, inertia).
  - Acceptance criteria: Parameter struct defined with defaults per ship type.
  - Dependencies: P054.
  - Status: Not started.

- [ ] P056 – Implement acceleration
  - Description: Implement acceleration calculation applying thrust to velocity vector.
  - Acceptance criteria: Acceleration increases speed in facing direction.
  - Dependencies: P055.
  - Status: Not started.

- [ ] P057 – Implement deceleration
  - Description: Implement deceleration/friction reducing velocity over time.
  - Acceptance criteria: Velocity decreases when no thrust applied.
  - Dependencies: P055.
  - Status: Not started.

- [ ] P058 – Implement rotation
  - Description: Implement ship rotation based on turn input and turn rate.
  - Acceptance criteria: Ship rotation changes with left/right input.
  - Dependencies: P055.
  - Status: Not started.

- [ ] P059 – Implement velocity and inertia
  - Description: Combine acceleration, deceleration, and rotation into velocity updates.
  - Acceptance criteria: Velocity reflects inertia; ship drifts after thrust stops.
  - Dependencies: P056, P057, P058.
  - Status: Not started.

- [ ] P060 – Implement maximum speed constraints
  - Description: Cap ship speed at maximum speed parameter.
  - Acceptance criteria: Ship cannot exceed max speed.
  - Dependencies: P059.
  - Status: Not started.

- [ ] P061 – Implement position updates
  - Description: Update ship position from velocity each tick.
  - Acceptance criteria: Position changes based on velocity.
  - Dependencies: P059.
  - Status: Not started.

- [ ] P062 – Add movement unit tests
  - Description: Write unit tests for acceleration, deceleration, rotation, position.
  - Acceptance criteria: Movement tests pass; `cargo test` passes.
  - Dependencies: P061.
  - Status: Not started.

- [ ] P063 – Implement fixed simulation tick
  - Description: Implement a fixed-interval simulation loop running game logic.
  - Acceptance criteria: Tick loop runs and updates ship states at intervals.
  - Dependencies: P061.
  - Status: Not started.

- [ ] P064 – Run simulation at approximately 20 Hz
  - Description: Tune simulation loop to run at ~20 ticks per second.
  - Acceptance criteria: Measured tick rate approximately 20 Hz.
  - Dependencies: P063.
  - Status: Not started.

- [ ] P065 – Document movement calculations
  - Description: Document movement formulas and parameters in docs/GAME_SIMULATION.md.
  - Acceptance criteria: Movement calculations documented with examples.
  - Dependencies: P064.
  - Status: Not started.

## Phase 7 – Multiplayer Networking

- [ ] P066 – Create WebSocket module
  - Description: Create `websocket` module for WebSocket connection handling.
  - Acceptance criteria: WebSocket module compiles and integrates with Axum.
  - Dependencies: P004.
  - Status: Not started.

- [ ] P067 – Add WebSocket endpoint
  - Description: Add WebSocket upgrade endpoint (e.g., /ws).
  - Acceptance criteria: WebSocket connections can be established.
  - Dependencies: P066.
  - Status: Not started.

- [ ] P068 – Implement WebSocket authentication
  - Description: Authenticate WebSocket connections using session token.
  - Acceptance criteria: Unauthenticated WebSocket connections rejected.
  - Dependencies: P030, P067.
  - Status: Not started.

- [ ] P069 – Define incoming client messages
  - Description: Define JSON message types for client-to-server messages.
  - Acceptance criteria: Incoming message types defined with Serde.
  - Dependencies: P067.
  - Status: Not started.

- [ ] P070 – Define outgoing server messages
  - Description: Define JSON message types for server-to-client messages.
  - Acceptance criteria: Outgoing message types defined with Serde.
  - Dependencies: P067.
  - Status: Not started.

- [ ] P071 – Implement player connection handling
  - Description: Handle player joining the world on WebSocket connect.
  - Acceptance criteria: Connected players added to world state.
  - Dependencies: P068.
  - Status: Not started.

- [ ] P072 – Implement player disconnection handling
  - Description: Handle player leaving the world on WebSocket disconnect.
  - Acceptance criteria: Disconnected players removed from world state.
  - Dependencies: P071.
  - Status: Not started.

- [ ] P073 – Implement movement input handling
  - Description: Process incoming movement input messages from clients.
  - Acceptance criteria: Movement inputs update pending ship input state.
  - Dependencies: P069.
  - Status: Not started.

- [ ] P074 – Connect movement inputs to simulation
  - Description: Apply pending movement inputs during simulation tick.
  - Acceptance criteria: Client movement inputs affect ship state in simulation.
  - Dependencies: P063, P073.
  - Status: Not started.

- [ ] P075 – Broadcast ship state updates
  - Description: Broadcast ship state to relevant clients each tick.
  - Acceptance criteria: Clients receive ship state updates.
  - Dependencies: P063, P070.
  - Status: Not started.

- [ ] P076 – Implement nearby-player visibility
  - Description: Only send updates for ships near the player (simple distance check).
  - Acceptance criteria: Players only see nearby ships.
  - Dependencies: P075.
  - Status: Not started.

- [ ] P077 – Add simple spatial grid if needed
  - Description: Add spatial partitioning for efficient nearby queries if performance requires.
  - Acceptance criteria: Nearby queries efficient for ~100 players.
  - Dependencies: P076.
  - Status: Not started.

- [ ] P078 – Add WebSocket tests
  - Description: Write tests for WebSocket connection, disconnection, message handling.
  - Acceptance criteria: WebSocket tests pass.
  - Dependencies: P078.
  - Status: Not started.

- [ ] P079 – Document WebSocket protocol
  - Description: Create docs/WEBSOCKET_PROTOCOL.md documenting message formats.
  - Acceptance criteria: WebSocket protocol documented with JSON examples.
  - Dependencies: P078.
  - Status: Not started.

## Phase 8 – Persistence

- [ ] P080 – Implement ship state serialization
  - Description: Define serialization format for ship state snapshots.
  - Acceptance criteria: Ship state can be serialized to and from database format.
  - Dependencies: P047.
  - Status: Not started.

- [ ] P081 – Implement periodic ship snapshots
  - Description: Implement background task that snapshots ship state periodically.
  - Acceptance criteria: Snapshots taken at configured interval.
  - Dependencies: P080.
  - Status: Not started.

- [ ] P082 – Save snapshots every 5 seconds
  - Description: Configure snapshot interval to 5 seconds.
  - Acceptance criteria: Ship state saved to database every 5 seconds.
  - Dependencies: P081.
  - Status: Not started.

- [ ] P083 – Implement persistence on disconnect
  - Description: Save ship state immediately when player disconnects.
  - Acceptance criteria: Ship state persisted on WebSocket disconnect.
  - Dependencies: P072, P080.
  - Status: Not started.

- [ ] P084 – Implement ship state restoration
  - Description: Restore ship state from database when player reconnects.
  - Acceptance criteria: Returning players resume at last saved position.
  - Dependencies: P080.
  - Status: Not started.

- [ ] P085 – Implement recovery after server restart
  - Description: Load all persisted ship state on server startup.
  - Acceptance criteria: World repopulated from database on restart.
  - Dependencies: P084.
  - Status: Not started.

- [ ] P086 – Test persistence
  - Description: Write tests for snapshot, restore, disconnect persistence.
  - Acceptance criteria: Persistence tests pass.
  - Dependencies: P085.
  - Status: Not started.

- [ ] P087 – Document persistence architecture
  - Description: Document persistence flow in docs/DATABASE.md or docs/GAME_SIMULATION.md.
  - Acceptance criteria: Persistence architecture documented.
  - Dependencies: P086.
  - Status: Not started.

## Phase 9 – Finalization

- [ ] P088 – Add missing integration tests
  - Description: Add integration tests covering HTTP + WebSocket flows.
  - Acceptance criteria: Full integration test suite passes.
  - Dependencies: P032, P043, P078, P086.
  - Status: Not started.

- [ ] P089 – Add basic performance tests
  - Description: Add load tests for ~100 concurrent connections.
  - Acceptance criteria: Server handles 100 concurrent WebSocket connections.
  - Dependencies: P078.
  - Status: Not started.

- [ ] P090 – Verify approximately 100 concurrent players
  - Description: Run concurrency verification with ~100 simulated players.
  - Acceptance criteria: Stable operation with ~100 concurrent players at 20 Hz.
  - Dependencies: P089.
  - Status: Not started.

- [ ] P091 – Complete API documentation
  - Description: Finalize docs/API.md with all endpoints.
  - Acceptance criteria: All REST endpoints documented.
  - Dependencies: P033, P044, P079.
  - Status: Not started.

- [ ] P092 – Complete developer documentation
  - Description: Finalize docs/DEVELOPMENT.md, docs/ARCHITECTURE.md.
  - Acceptance criteria: Developer docs complete and accurate.
  - Dependencies: P091.
  - Status: Not started.

- [ ] P093 – Review security
  - Description: Security review of authentication, input validation, SQL injection.
  - Acceptance criteria: Security issues identified and addressed.
  - Dependencies: P032, P043.
  - Status: Not started.

- [ ] P094 – Review architecture
  - Description: Architecture review against separation rules.
  - Acceptance criteria: Movement independent of Axum/PostgreSQL; WebSocket handlers free of simulation logic.
  - Dependencies: P065, P079.
  - Status: Not started.

- [ ] P095 – Verify Docker-based startup
  - Description: Verify full stack starts via Docker Compose.
  - Acceptance criteria: `docker compose up` starts backend and PostgreSQL.
  - Dependencies: P021.
  - Status: Not started.

- [ ] P096 – Update README
  - Description: Update README with final project status and links.
  - Acceptance criteria: README reflects current state.
  - Dependencies: P092.
  - Status: Not started.

- [ ] P097 – Produce final project status report
  - Description: Write final status report summarizing completed work.
  - Acceptance criteria: Status report exists and is accurate.
  - Dependencies: P096.
  - Status: Not started.