# Initial Setup Guide

This guide walks through setting up `ship-mmo-backend` from scratch on a new machine.

## 1. Prerequisites

- **Rust stable** (`cargo`, `rustc`)
- **Git**
- **PostgreSQL 16+** installed locally on the host

## 2. Clone the Repository

```powershell
git clone https://github.com/emlegend/shipmmo.git
cd shipmmo
```

## 3. Configure Environment Variables

Copy `.env.example` to `.env`:

```powershell
Copy-Item .env.example .env
```

On Linux or macOS:

```bash
cp .env.example .env
```

Edit `.env` and set `PGPASSWORD` (and `DATABASE_URL` if used by `sqlx-cli`) to match your local PostgreSQL `postgres` user password.

## 4. Create the Database and Tables

Ensure the PostgreSQL service is running on port `5432`.

Create the `ship_mmo` database:

```powershell
psql -U postgres -h 127.0.0.1 -p 5432 -c "CREATE DATABASE ship_mmo;"
```

Create the tables (`users`, `player_profiles`, `ships`, `sessions`) using `sqlx migrate run` (if `sqlx-cli` is installed) or directly with `psql`:

```powershell
psql -U postgres -h 127.0.0.1 -p 5432 -d ship_mmo -c "
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS player_profiles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS ships (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    player_profile_id UUID NOT NULL REFERENCES player_profiles(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    ship_type TEXT NOT NULL DEFAULT 'default',
    pos_x DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    pos_y DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    vel_x DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    vel_y DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    rotation DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token TEXT NOT NULL UNIQUE,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
"
```

## 5. Start the Backend

On Windows (PowerShell):

```powershell
.\start.ps1
```

On Linux or macOS (Bash):

```bash
chmod +x start.sh
./start.sh
```

## 6. Verify

Check that the server and database connection are healthy:

```powershell
Invoke-RestMethod http://127.0.0.1:3000/
Invoke-RestMethod http://127.0.0.1:3000/health
```

Expected output:

```text
ship-mmo-backend is running
@{status=ok}
```
