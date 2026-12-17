//! Ship state persistence, periodic snapshots, and recovery (Phase 8).

use std::time::Duration;

use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use tokio::sync::watch;
use tracing::{error, info};
use uuid::Uuid;

use crate::world::{RuntimeShipState, WorldCoord, WorldState};

/// Interval between periodic world snapshots (5 seconds, P082).
pub const SNAPSHOT_INTERVAL: Duration = Duration::from_secs(5);

/// Serializable snapshot of a ship's persistent state (P080).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShipSnapshot {
    /// Ship ID.
    pub ship_id: Uuid,
    /// World X coordinate.
    pub pos_x: f64,
    /// World Y coordinate.
    pub pos_y: f64,
    /// Velocity X component.
    pub vel_x: f64,
    /// Velocity Y component.
    pub vel_y: f64,
    /// Facing angle in radians.
    pub rotation: f64,
}

impl From<&RuntimeShipState> for ShipSnapshot {
    fn from(ship: &RuntimeShipState) -> Self {
        Self {
            ship_id: ship.ship_id,
            pos_x: ship.position.x,
            pos_y: ship.position.y,
            vel_x: ship.velocity.x,
            vel_y: ship.velocity.y,
            rotation: ship.rotation,
        }
    }
}

/// Saves a single ship's runtime state to PostgreSQL (P083).
pub async fn save_ship_state(pool: &PgPool, ship: &RuntimeShipState) -> Result<(), sqlx::Error> {
    let snap = ShipSnapshot::from(ship);
    sqlx::query(
        "UPDATE ships
         SET pos_x = $1, pos_y = $2, vel_x = $3, vel_y = $4, rotation = $5, updated_at = now()
         WHERE id = $6",
    )
    .bind(snap.pos_x)
    .bind(snap.pos_y)
    .bind(snap.vel_x)
    .bind(snap.vel_y)
    .bind(snap.rotation)
    .bind(snap.ship_id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Saves all active ships in `world` to PostgreSQL (P081).
pub async fn save_world_snapshot(pool: &PgPool, world: &WorldState) -> Result<usize, sqlx::Error> {
    let ships = world.all_ships();
    let mut saved = 0;
    for ship in &ships {
        save_ship_state(pool, ship).await?;
        saved += 1;
    }
    Ok(saved)
}

/// Restores the first ship owned by `user_id` from PostgreSQL into a [`RuntimeShipState`] (P084).
pub async fn restore_ship_for_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<RuntimeShipState>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT s.id, s.player_profile_id, s.name, s.ship_type, s.pos_x, s.pos_y, s.vel_x, s.vel_y, s.rotation
         FROM ships s
         INNER JOIN player_profiles p ON p.id = s.player_profile_id
         WHERE p.user_id = $1
         ORDER BY s.created_at ASC
         LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };

    Ok(Some(RuntimeShipState::new(
        row.try_get("id")?,
        row.try_get("player_profile_id")?,
        row.try_get("name")?,
        row.try_get("ship_type")?,
        WorldCoord::new(row.try_get("pos_x")?, row.try_get("pos_y")?),
        WorldCoord::new(row.try_get("vel_x")?, row.try_get("vel_y")?),
        row.try_get("rotation")?,
    )))
}

/// Loads all persisted ships from PostgreSQL into `world` on server startup (P085).
pub async fn recover_world_on_startup(
    pool: &PgPool,
    world: &WorldState,
) -> Result<usize, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, player_profile_id, name, ship_type, pos_x, pos_y, vel_x, vel_y, rotation
         FROM ships",
    )
    .fetch_all(pool)
    .await?;

    let mut count = 0;
    for row in &rows {
        let ship = RuntimeShipState::new(
            row.try_get("id")?,
            row.try_get("player_profile_id")?,
            row.try_get("name")?,
            row.try_get("ship_type")?,
            WorldCoord::new(row.try_get("pos_x")?, row.try_get("pos_y")?),
            WorldCoord::new(row.try_get("vel_x")?, row.try_get("vel_y")?),
            row.try_get("rotation")?,
        );
        world.add_ship(ship);
        count += 1;
    }
    Ok(count)
}

/// Background task that periodically saves all active ship states every 5 seconds (P081, P082).
pub async fn run_persistence_loop(
    pool: PgPool,
    world: WorldState,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let mut interval = tokio::time::interval(SNAPSHOT_INTERVAL);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = interval.tick() => {
                if world.ship_count() > 0 {
                    if let Err(err) = save_world_snapshot(&pool, &world).await {
                        error!("periodic world snapshot failed: {err}");
                    }
                }
            }
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    if let Err(err) = save_world_snapshot(&pool, &world).await {
                        error!("final shutdown snapshot failed: {err}");
                    } else {
                        info!("saved final world snapshot on shutdown");
                    }
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_serializes_from_runtime_ship_state() {
        let ship = RuntimeShipState::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            "Endeavour".into(),
            "sloop".into(),
            WorldCoord::new(12.5, -34.0),
            WorldCoord::new(5.0, 2.0),
            1.25,
        );
        let snap = ShipSnapshot::from(&ship);
        assert_eq!(snap.ship_id, ship.ship_id);
        assert_eq!(snap.pos_x, 12.5);
        assert_eq!(snap.pos_y, -34.0);
        assert_eq!(snap.vel_x, 5.0);
        assert_eq!(snap.vel_y, 2.0);
        assert_eq!(snap.rotation, 1.25);

        let json = serde_json::to_string(&snap).unwrap();
        let decoded: ShipSnapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, snap);
    }

    #[test]
    fn snapshot_interval_is_five_seconds() {
        assert_eq!(SNAPSHOT_INTERVAL, Duration::from_secs(5));
    }
}
