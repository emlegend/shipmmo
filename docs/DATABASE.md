# Database Documentation

This document describes the PostgreSQL database schema, relationships, migration workflow, and persistence strategy for the ship-mmo-backend.

## Overview

The database uses PostgreSQL with the `uuid-ossp` extension (for `gen_random_uuid()`) and is managed entirely through SQLx migrations. The schema supports:

- User authentication (email + Argon2 password hash)
- Player profiles (display name, linked to users)
- Persistent ship data (position, velocity, rotation, type)
- Authentication sessions (token-based, with expiration)

Active game state (ship positions, velocities, nearby players) is kept in server memory during runtime and persisted periodically to the database.

## Entity Relationship Diagram

```mermaid
erDiagram
    USERS ||--o{ PLAYER_PROFILES : "has one"
    USERS ||--o{ SESSIONS : "has many"
    PLAYER_PROFILES ||--o{ SHIPS : "owns many"

    USERS {
        uuid id PK
        text email UK
        text password_hash
        timestamptz created_at
    }

    PLAYER_PROFILES {
        uuid id PK
        uuid user_id FK
        text name
        timestamptz created_at
    }

    SHIPS {
        uuid id PK
        uuid player_profile_id FK
        text name
        text ship_type
        double_precision pos_x
        double_precision pos_y
        double_precision vel_x
        double_precision vel_y
        double_precision rotation
        timestamptz created_at
        timestamptz updated_at
    }

    SESSIONS {
        uuid id PK
        uuid user_id FK
        text token UK
        timestamptz expires_at
        timestamptz created_at
    }
```

## Table Schemas

### users (Migration 002)

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| id | UUID | PRIMARY KEY, DEFAULT gen_random_uuid() | Unique user identifier |
| email | TEXT | NOT NULL, UNIQUE | User's email address (login identifier) |
| password_hash | TEXT | NOT NULL | Argon2-hashed password |
| created_at | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Account creation timestamp |

**Indexes:**
- Primary key on `id`
- Unique index on `email`

**Purpose:** Core authentication table. Email is the unique login credential. Passwords are never stored in plaintext — only the Argon2 hash is persisted (see Phase 3 tasks P023–P033).

---

### player_profiles (Migration 003)

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| id | UUID | PRIMARY KEY, DEFAULT gen_random_uuid() | Unique profile identifier |
| user_id | UUID | NOT NULL, REFERENCES users(id) ON DELETE CASCADE | Owning user |
| name | TEXT | NOT NULL | Display name in the game world |
| created_at | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Profile creation timestamp |

**Indexes:**
- Primary key on `id`
- Foreign key index on `user_id` (automatic from REFERENCES)

**Purpose:** Separates player identity from authentication credentials. A user has exactly one profile (enforced by application logic, not a unique constraint on `user_id` to allow future flexibility). The profile name is what other players see.

---

### ships (Migration 004)

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| id | UUID | PRIMARY KEY, DEFAULT gen_random_uuid() | Unique ship identifier |
| player_profile_id | UUID | NOT NULL, REFERENCES player_profiles(id) ON DELETE CASCADE | Owning profile |
| name | TEXT | NOT NULL | Ship display name |
| ship_type | TEXT | NOT NULL, DEFAULT 'default' | Ship class/type identifier |
| pos_x | DOUBLE PRECISION | NOT NULL, DEFAULT 0.0 | Persistent X position |
| pos_y | DOUBLE PRECISION | NOT NULL, DEFAULT 0.0 | Persistent Y position |
| vel_x | DOUBLE PRECISION | NOT NULL, DEFAULT 0.0 | Persistent X velocity |
| vel_y | DOUBLE PRECISION | NOT NULL, DEFAULT 0.0 | Persistent Y velocity |
| rotation | DOUBLE PRECISION | NOT NULL, DEFAULT 0.0 | Persistent rotation (radians) |
| created_at | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Ship creation timestamp |
| updated_at | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Last persistence update |

**Indexes:**
- Primary key on `id`
- Foreign key index on `player_profile_id` (automatic from REFERENCES)

**Purpose:** Persistent ship data. The position, velocity, and rotation columns store the last saved snapshot from the simulation (see Phase 8 persistence tasks P080–P087). During active gameplay, authoritative state lives in memory; these columns are updated periodically (every ~5 seconds) and on disconnect.

**Ship Types:** The `ship_type` column allows future expansion (e.g., "fighter", "cargo", "scout"). The default is `'default'`. Movement parameters per type will be defined in the simulation module (Phase 6).

---

### sessions (Migration 005)

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| id | UUID | PRIMARY KEY, DEFAULT gen_random_uuid() | Unique session identifier |
| user_id | UUID | NOT NULL, REFERENCES users(id) ON DELETE CASCADE | Owning user |
| token | TEXT | NOT NULL, UNIQUE | Opaque session token (sent to client) |
| expires_at | TIMESTAMPTZ | NOT NULL | Session expiration timestamp |
| created_at | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Session creation timestamp |

**Indexes:**
- Primary key on `id`
- Unique index on `token`
- Foreign key index on `user_id` (automatic from REFERENCES)

**Purpose:** Authentication sessions for both HTTP API and WebSocket connections. The `token` is a cryptographically random string returned to the client on login (P027–P028) and presented on subsequent requests (Authorization header or WebSocket handshake). Expired sessions are cleaned up by application logic or a periodic job.

---

## Relationships and Cascading

| Parent Table | Child Table | FK Column | On Delete |
|--------------|-------------|-----------|-----------|
| users | player_profiles | user_id | CASCADE |
| users | sessions | user_id | CASCADE |
| player_profiles | ships | player_profile_id | CASCADE |

**Cascade behavior:**
- Deleting a `users` row automatically deletes the associated `player_profiles` and all `sessions`.
- Deleting a `player_profiles` row automatically deletes all owned `ships`.
- This ensures no orphaned data when accounts are removed.

**Application-level constraints:**
- A user should have exactly one player profile (enforced at registration).
- A player profile can own multiple ships.
- Sessions are cleaned up on logout and by expiration checks.

---

## Migration Workflow

### Tooling

- **SQLx CLI** (`sqlx migrate`) manages migrations.
- Migrations live in `migrations/` and are named with a 4-digit prefix and descriptive suffix: `0001_init.sql`, `0002_users.sql`, etc.
- Each migration file contains `-- Up` and `-- Down` sections.
- SQLx tracks applied migrations in its own `_sqlx_migrations` table.

### Creating a New Migration

```bash
# From the ship-mmo-backend directory
sqlx migrate add descriptive_name
```

This creates a new `migrations/XXXX_descriptive_name.sql` file with empty Up/Down sections.

### Applying Migrations

```bash
# Apply all pending migrations (requires running PostgreSQL)
sqlx migrate run

# Or via the application on startup (if configured)
```

### Reverting Migrations

```bash
# Revert the last migration
sqlx migrate revert
```

**Note:** The `001_init.sql` migration is a no-op skeleton establishing the directory. Real schema begins at `002_users.sql`.

### Development Workflow

1. Write the migration SQL (Up + Down).
2. Run `sqlx migrate run` against a local PostgreSQL (see P021/P022 for Docker Compose setup).
3. Verify the schema with `psql` or a GUI tool.
4. Commit the migration file to version control.
5. For schema changes to existing tables, create a new migration — never edit applied migrations.

### Production Deployment

- Migrations are applied as part of the deployment pipeline before starting the new binary.
- The `_sqlx_migrations` table ensures idempotent application.
- Down migrations are tested in staging but rarely used in production (prefer forward fixes).

---

## Indexes and Constraints Summary

| Table | Index/Constraint | Columns | Type |
|-------|------------------|---------|------|
| users | PRIMARY KEY | id | PRIMARY KEY |
| users | UNIQUE | email | UNIQUE INDEX |
| player_profiles | PRIMARY KEY | id | PRIMARY KEY |
| player_profiles | FOREIGN KEY | user_id → users.id | FK + CASCADE |
| ships | PRIMARY KEY | id | PRIMARY KEY |
| ships | FOREIGN KEY | player_profile_id → player_profiles.id | FK + CASCADE |
| sessions | PRIMARY KEY | id | PRIMARY KEY |
| sessions | UNIQUE | token | UNIQUE INDEX |
| sessions | FOREIGN KEY | user_id → users.id | FK + CASCADE |

**Additional indexes to consider (future):**
- `ships(player_profile_id)` for listing a player's ships (automatically indexed by FK in PostgreSQL).
- `sessions(expires_at)` for efficient expiration cleanup.
- Partial index on `sessions(token) WHERE expires_at > now()` for active session lookups.

---

## Connection Configuration

The application builds the PostgreSQL connection URL from `PgConfig` (see `src/pg_config.rs`):

```
postgresql://{user}:{password}@{host}:{port}/{database}
```

- User and password are percent-encoded to handle special characters safely.
- Defaults: host=`127.0.0.1`, port=`5432`, database=`ship_mmo`, user=`postgres`, password=empty.
- Override via `PGHOST`, `PGPORT`, `PGDATABASE`, `PGUSER`, `PGPASSWORD` environment variables.
- Connection pool: max 5 connections, 5s acquire timeout, 30s idle timeout (see `src/db.rs`).

---

## Persistence and Recovery

### Runtime State vs. Persistent State

| State | Location | Persisted |
|-------|----------|-----------|
| Active ship position/velocity/rotation | In-memory `World` (Phase 5) | Periodically (every ~5s) + on disconnect |
| Player profile, ship metadata | Database | Immediately on create/update |
| Sessions | Database | Immediately on create/delete |

### Recovery After Restart

On server startup (Phase 8, P085):
1. Database connection pool is established.
2. All ships are loaded from the `ships` table into the in-memory `World`.
3. Each ship resumes at its last saved `pos_x`, `pos_y`, `vel_x`, `vel_y`, `rotation`.
4. Players reconnecting find their ships at the persisted positions.

### Snapshot Interval

- Configured at 5 seconds (Phase 8, P082).
- Background task iterates all ships in the `World`, serializes their state, and runs an `UPDATE` on the `ships` table.
- Uses `updated_at = now()` to track last persistence time.

### Disconnect Persistence

When a WebSocket disconnects (Phase 8, P083):
- The ship's current in-memory state is immediately persisted to the database.
- This ensures no position/velocity loss between the periodic snapshot and the disconnect.

---

## Security Notes

- **Passwords:** Never stored in plaintext. Argon2id hashing via `argon2` crate (Phase 3, P023).
- **Session tokens:** Opaque, cryptographically random strings. Stored only as plaintext in `sessions.token`; validated by exact match + expiration check.
- **SQL Injection:** All queries use SQLx's compile-time checked query macros (`sqlx::query!`, `sqlx::query_as!`) or parameterized statements. No string concatenation for SQL.
- **Connection URL:** Built programmatically from validated `PgConfig` fields; never logged (see `src/error.rs` `DbError` which omits the URL).

---

## Future Schema Extensions (Planned)

| Feature | Expected Tables/Columns | Phase |
|---------|------------------------|-------|
| Ship type definitions | `ship_types` table (max_speed, accel, turn_rate) | Phase 6 |
| World sectors / spatial grid | `sectors` or spatial index on ships | Phase 7 |
| Chat / messaging | `messages` table | Phase 7+ |
| Guilds / factions | `guilds`, `guild_members` | Phase 7+ |
| Persistent world objects | `world_objects` (stations, asteroids) | Phase 8+ |
| Leaderboards / statistics | `statistics` table | Phase 9+ |

These are noted for planning purposes only; no implementation exists yet.

---

## Quick Reference

| Task | Migration File | Description |
|------|----------------|-------------|
| P015 | 001_init.sql | Skeleton migration |
| P016 | 002_users.sql | Authentication users |
| P017 | 003_player_profiles.sql | Player display profiles |
| P018 | 004_ships.sql | Persistent ship state |
| P019 | 005_sessions.sql | Auth sessions |

**Last updated:** After P020 completion (this document).  
**Next documentation tasks:** P022 (local database setup in DEVELOPMENT.md), P033 (authentication docs in API.md), P044 (ship management docs in API.md), P079 (WebSocket protocol docs).