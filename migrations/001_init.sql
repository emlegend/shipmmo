-- Up
-- Initial migration for ship-mmo-backend
-- This migration creates the base schema for the MMO backend.
-- Individual tables are added in subsequent migrations per task.

-- Create a schema version table if not using sqlx's built-in one
-- (sqlx manages its own _sqlx_migrations table automatically)

-- No tables in this initial migration; it establishes the migrations directory.
-- Subsequent migrations will add:
--   - users (P016)
--   - player_profiles (P017)
--   - ships (P018)
--   - sessions (P019)

-- This migration exists solely to initialize the migrations directory.

-- Down
-- No-op: this is the first migration, nothing to revert.
-- Rolling back would require dropping tables created by later migrations first.