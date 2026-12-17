#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

if [ ! -f ".env" ]; then
    cp ".env.example" ".env"
    echo "Created .env from .env.example. Update PGPASSWORD if needed."
fi

if command -v sqlx >/dev/null 2>&1; then
    echo "Running database migrations..."
    sqlx migrate run
else
    echo "sqlx-cli not found; skipping automatic migrations."
fi

echo "Starting ship-mmo-backend..."
cargo run
