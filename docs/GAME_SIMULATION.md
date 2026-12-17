# Game Simulation Architecture

This document describes the in-memory world state (Phase 5) and server-authoritative ship movement simulation (Phase 6).

## World Architecture

Active game state is kept in server memory inside `WorldState` (`src/world/storage.rs`), backed by a thread-safe `DashMap<Uuid, RuntimeShipState>`.

- **Separation of Concerns:** `src/world/` has no dependencies on Axum or PostgreSQL.
- **Coordinates (`WorldCoord`):** 2D `f64` coordinates (`x`, `y`) with vector addition, subtraction, magnitude, and Euclidean distance.
- **Runtime State (`RuntimeShipState`):** Holds `ship_id`, `player_profile_id`, `name`, `ship_type`, `position`, `velocity`, `rotation`, pending `MovementInput`, and `MovementParams`.

## Ship Movement Simulation

The simulation runs in a fixed-interval loop (`run_simulation_loop` in `src/world/movement.rs`) at **20 Hz** (`TICK_RATE_HZ = 20`, `TICK_DURATION = 50 ms`, `dt = 0.05 s`).

### Per-Tick Update Order

Each tick (`step_ship`) applies the following steps in order:

1. **Rotation:**
   - `turn_left`: `rotation -= turn_rate * dt`
   - `turn_right`: `rotation += turn_rate * dt`
   - Wrapped to `[0, 2 * pi)` via `rem_euclid(TAU)`.
2. **Acceleration:**
   - When `thrust` is `true`, adds `(cos(rotation), sin(rotation)) * acceleration * dt` to `velocity`.
3. **Deceleration (Inertia & Braking):**
   - When `thrust` is `false`, reduces speed by `deceleration * dt` (passive water drag), clamped at `0`.
   - When `brake` is `true`, adds `brake_deceleration` to the deceleration rate.
4. **Max Speed Clamp:**
   - If `velocity.magnitude() > max_speed`, scales `velocity` down to `max_speed`.
5. **Position Update:**
   - `position += velocity * dt`.

### Default Movement Parameters

| Ship Type | Acceleration | Deceleration | Brake Decel | Max Speed | Turn Rate (rad/s) |
| --- | --- | --- | --- | --- | --- |
| `default` | 120.0 | 30.0 | 100.0 | 200.0 | 2.5 |
| `sloop` | 150.0 | 35.0 | 120.0 | 240.0 | 3.2 |
| `galleon` | 90.0 | 20.0 | 80.0 | 160.0 | 1.8 |
