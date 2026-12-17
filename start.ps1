$ErrorActionPreference = "Stop"

Set-Location $PSScriptRoot

if (-not (Test-Path ".env")) {
    Copy-Item ".env.example" ".env"
    Write-Host "Created .env from .env.example. Update PGPASSWORD if needed."
}

if (Get-Command sqlx -ErrorAction SilentlyContinue) {
    Write-Host "Running database migrations..."
    sqlx migrate run
} else {
    Write-Host "sqlx-cli not found; skipping automatic migrations."
}

Write-Host "Starting ship-mmo-backend..."
cargo run
