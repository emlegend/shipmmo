//! Ship movement physics and 20 Hz simulation loop (P056–P064).
//!
//! This module has no dependencies on Axum or PostgreSQL.

use std::{f64::consts::TAU, time::Duration};

use tokio::sync::{broadcast, watch};

use super::{
    coords::WorldCoord,
    state::{MovementInput, RuntimeShipState},
    storage::WorldState,
};

/// Target simulation tick rate in Hz (P064).
pub const TICK_RATE_HZ: u64 = 20;

/// Fixed duration of one simulation tick (50 ms at 20 Hz).
pub const TICK_DURATION: Duration = Duration::from_millis(1000 / TICK_RATE_HZ);

/// Fixed delta time in seconds per tick (0.05 s at 20 Hz).
pub const TICK_DT_SECS: f64 = 1.0 / (TICK_RATE_HZ as f64);

/// Updates ship rotation based on turn inputs and turn rate (P058).
pub fn apply_rotation(rotation: f64, input: MovementInput, turn_rate: f64, dt: f64) -> f64 {
    let mut delta = 0.0;
    if input.turn_left {
        delta -= turn_rate * dt;
    }
    if input.turn_right {
        delta += turn_rate * dt;
    }
    (rotation + delta).rem_euclid(TAU)
}

/// Applies forward thrust acceleration in the ship's facing direction (P056).
pub fn apply_acceleration(
    velocity: WorldCoord,
    rotation: f64,
    input: MovementInput,
    acceleration: f64,
    dt: f64,
) -> WorldCoord {
    if !input.thrust {
        return velocity;
    }
    let dir = WorldCoord::new(rotation.cos(), rotation.sin());
    WorldCoord::new(
        velocity.x + dir.x * acceleration * dt,
        velocity.y + dir.y * acceleration * dt,
    )
}

/// Applies passive water drag and optional braking deceleration (P057).
pub fn apply_deceleration(
    velocity: WorldCoord,
    input: MovementInput,
    deceleration: f64,
    brake_deceleration: f64,
    dt: f64,
) -> WorldCoord {
    let speed = velocity.magnitude();
    if speed <= f64::EPSILON {
        return WorldCoord::default();
    }

    let total_decel = if input.brake {
        deceleration + brake_deceleration
    } else if input.thrust {
        0.0
    } else {
        deceleration
    };

    if total_decel <= 0.0 {
        return velocity;
    }

    let new_speed = (speed - total_decel * dt).max(0.0);
    let scale = new_speed / speed;
    WorldCoord::new(velocity.x * scale, velocity.y * scale)
}

/// Caps velocity magnitude at `max_speed` (P060).
pub fn clamp_max_speed(velocity: WorldCoord, max_speed: f64) -> WorldCoord {
    let speed = velocity.magnitude();
    if speed > max_speed && speed > f64::EPSILON {
        let scale = max_speed / speed;
        WorldCoord::new(velocity.x * scale, velocity.y * scale)
    } else {
        velocity
    }
}

/// Updates ship position from velocity over `dt` seconds (P061).
pub fn update_position(position: WorldCoord, velocity: WorldCoord, dt: f64) -> WorldCoord {
    WorldCoord::new(position.x + velocity.x * dt, position.y + velocity.y * dt)
}

/// Advances a single ship's state by `dt` seconds (P059).
pub fn step_ship(ship: &mut RuntimeShipState, dt: f64) {
    ship.rotation = apply_rotation(ship.rotation, ship.input, ship.params.turn_rate, dt);
    let mut vel = apply_acceleration(
        ship.velocity,
        ship.rotation,
        ship.input,
        ship.params.acceleration,
        dt,
    );
    vel = apply_deceleration(
        vel,
        ship.input,
        ship.params.deceleration,
        ship.params.brake_deceleration,
        dt,
    );
    ship.velocity = clamp_max_speed(vel, ship.params.max_speed);
    ship.position = update_position(ship.position, ship.velocity, dt);
}

/// Advances all ships in the world by one fixed simulation tick (P063).
pub fn step_world(world: &WorldState, dt: f64) {
    world.for_each_ship_mut(|ship| step_ship(ship, dt));
}

/// Runs the fixed-interval (~20 Hz) simulation loop until `shutdown_rx` signals `true` (P064, P075).
pub async fn run_simulation_loop(
    world: WorldState,
    broadcast_tx: Option<broadcast::Sender<Vec<RuntimeShipState>>>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let mut interval = tokio::time::interval(TICK_DURATION);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = interval.tick() => {
                step_world(&world, TICK_DT_SECS);
                if let Some(ref tx) = broadcast_tx {
                    if tx.receiver_count() > 0 {
                        let _ = tx.send(world.all_ships());
                    }
                }
            }
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn test_ship() -> RuntimeShipState {
        RuntimeShipState::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            "TestShip".into(),
            "default".into(),
            WorldCoord::default(),
            WorldCoord::default(),
            0.0,
        )
    }

    #[test]
    fn acceleration_increases_speed_in_facing_direction() {
        let mut ship = test_ship();
        ship.input.thrust = true;
        step_ship(&mut ship, 0.5);
        assert!(ship.velocity.x > 0.0);
        assert!(ship.velocity.y.abs() < 1e-9);
        assert!(ship.position.x > 0.0);
    }

    #[test]
    fn deceleration_reduces_velocity_when_no_thrust() {
        let mut ship = test_ship();
        ship.velocity = WorldCoord::new(100.0, 0.0);
        step_ship(&mut ship, 0.5);
        assert!(ship.velocity.x < 100.0);
        assert!(ship.velocity.x > 0.0);
    }

    #[test]
    fn rotation_changes_with_turn_inputs() {
        let mut ship = test_ship();
        ship.input.turn_right = true;
        step_ship(&mut ship, 0.5);
        assert!(ship.rotation > 0.0);

        let prev = ship.rotation;
        ship.input.turn_right = false;
        ship.input.turn_left = true;
        step_ship(&mut ship, 0.5);
        assert!((ship.rotation - (prev - ship.params.turn_rate * 0.5)).abs() < 1e-9);
    }

    #[test]
    fn max_speed_is_capped() {
        let mut ship = test_ship();
        ship.input.thrust = true;
        for _ in 0..200 {
            step_ship(&mut ship, TICK_DT_SECS);
        }
        assert!(ship.velocity.magnitude() <= ship.params.max_speed + 1e-9);
    }

    #[test]
    fn step_world_updates_all_ships() {
        let world = WorldState::new();
        let mut ship = test_ship();
        ship.input.thrust = true;
        let id = ship.ship_id;
        world.add_ship(ship);

        step_world(&world, TICK_DT_SECS);
        let updated = world.get_ship(id).unwrap();
        assert!(updated.position.x > 0.0);
    }

    #[test]
    fn hundred_ships_simulate_20_ticks_well_under_budget() {
        let world = WorldState::new();
        for i in 0..100 {
            let mut ship = test_ship();
            ship.position = WorldCoord::new((i as f64) * 50.0, (i as f64) * 25.0);
            ship.input.thrust = true;
            ship.input.turn_right = i % 2 == 0;
            world.add_ship(ship);
        }

        let start = std::time::Instant::now();
        for _ in 0..20 {
            step_world(&world, TICK_DT_SECS);
        }
        let elapsed = start.elapsed();
        assert_eq!(world.ship_count(), 100);
        // 20 ticks = 1 second of game time; must finish far faster than 1 second.
        assert!(elapsed < Duration::from_millis(500));
    }
}
