# Development Guide

This guide explains how to set up and run the `ship-mmo-backend` project locally with PostgreSQL running directly on the host machine.

## Prerequisites

- Rust stable toolchain (`cargo`, `rustc`)
- Git
- PostgreSQL 16+ installed locally on the host
- Optional: `sqlx-cli` for running SQLx migrations manually (`cargo install sqlx-cli --no-default-features --features postgres`)

## Local PostgreSQL Setup (Host)

1. Install PostgreSQL for your OS (for example via the official PostgreSQL installer on Windows, `brew install postgresql@17` on macOS, or `apt install postgresql` on Ubuntu/Debian) and ensure the PostgreSQL service is running on port `5432`.

2. Create the `ship_mmo` database (using `psql` or pgAdmin):

```sql
CREATE DATABASE ship_mmo;
```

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

2. Update `.env` with your local host PostgreSQL credentials:

| Variable | Default | Description |
| --- | --- | --- |
| `PGHOST` | `127.0.0.1` | PostgreSQL host |
| `PGPORT` | `5432` | PostgreSQL port |
| `PGDATABASE` | `ship_mmo` | Database name |
| `PGUSER` | `postgres` | Database user |
| `PGPASSWORD` | empty | Your local PostgreSQL password (never commit real secrets) |

Note: `DATABASE_URL` is also loaded for compatibility, and `sqlx-cli` uses it when running migrations.

## Running Migrations

Database schema migrations live in `migrations/`. Apply them to your host PostgreSQL instance with:

```powershell
sqlx migrate run
```

See [docs/DATABASE.md](DATABASE.md) for the full schema, ER diagram, and migration details.

## Running the Backend

Start the Rust server (requires host PostgreSQL to be running and reachable):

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
