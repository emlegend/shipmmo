# Development Guide

This guide explains how to set up and run the `ship-mmo-backend` project locally, including starting and configuring the local PostgreSQL database.

## Prerequisites

- Rust stable toolchain (`cargo`, `rustc`)
- Git
- Docker Engine with the Docker Compose plugin (`docker compose`)
- Optional: `sqlx-cli` for running SQLx migrations manually (`cargo install sqlx-cli --no-default-features --features postgres`)

## Environment Configuration

The backend reads configuration from environment variables, optionally seeded from a local `.env` file in `ship-mmo-backend/`.

1. Copy the example environment file:

```powershell
Copy-Item .env.example .env
```

On Linux or macOS:

```bash
cp .env.example .env
```

2. Review the database settings in `.env`. The default local development values match `docker-compose.yml`:

| Variable | Default | Description |
| --- | --- | --- |
| `PGHOST` | `127.0.0.1` | PostgreSQL host |
| `PGPORT` | `5432` | PostgreSQL port |
| `PGDATABASE` | `ship_mmo` | Database name |
| `PGUSER` | `postgres` | Database user |
| `PGPASSWORD` | `postgres` (in `docker-compose.yml`) | Database password (never commit real secrets) |

Note: `DATABASE_URL` is also loaded for compatibility, and `sqlx-cli` uses it when running migrations.

## Local PostgreSQL Setup (Docker Compose)

A local PostgreSQL 17 instance is defined in `docker-compose.yml` at the root of `ship-mmo-backend/`.

### Start PostgreSQL

```powershell
docker compose up -d
```

This starts the `ship-mmo-postgres` container on port `5432` with database `ship_mmo`, user `postgres`, and a persistent Docker volume `ship-mmo-postgres-data`.

### Check Database Status

```powershell
docker compose ps
```

Wait until the container healthcheck reports `healthy` (runs `pg_isready -U postgres -d ship_mmo`).

### Stop PostgreSQL

```powershell
docker compose down
```

To also remove the persistent database volume (wipes all local data):

```powershell
docker compose down -v
```

## Running Migrations

Database schema migrations live in `migrations/`. If you have `sqlx-cli` installed, apply them with:

```powershell
sqlx migrate run
```

See [docs/DATABASE.md](DATABASE.md) for the full schema, ER diagram, and migration details.

## Running the Backend

Start the Rust server (requires PostgreSQL to be running and reachable):

```powershell
cargo run
```

Verify the server and database connection:

```powershell
Invoke-RestMethod http://127.0.0.1:3000/
Invoke-RestMethod http://127.0.0.1:3000/health
```

`GET /health` returns `{"status":"ok"}` (HTTP 200) when PostgreSQL is reachable, or `{"status":"unavailable"}` (HTTP 503) if the database query fails.

## Verification Commands

Run these checks before committing changes:

```powershell
cargo fmt --check
cargo check
cargo test
```
