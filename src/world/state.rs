//! Runtime ship state, movement inputs, and movement parameters (P047, P054, P055).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::coords::WorldCoord;

/// Client movement input for a single ship (P054).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovementInput {
    /// Apply forward thrust.
    pub thrust: bool,
    /// Apply braking / reverse deceleration.
    pub brake: bool,
    /// Rotate counter-clockwise.
    pub turn_left: bool,
    /// Rotate clockwise.
    pub turn_right: bool,
}

/// Ship-type movement parameters (P055).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MovementParams {
    /// Forward acceleration in world units per second^2.
    pub acceleration: f64,
    /// Passive water drag / deceleration in world units per second^2.
    pub deceleration: f64,
    /// Extra braking deceleration when `brake` is active.
    pub brake_deceleration: f64,
    /// Maximum speed in world units per second.
    pub max_speed: f64,
    /// Turn rate in radians per second.
    pub turn_rate: f64,
}

impl Default for MovementParams {
    fn default() -> Self {
        Self {
            acceleration: 120.0,
            deceleration: 30.0,
            brake_deceleration: 100.0,
            max_speed: 200.0,
            turn_rate: 2.5,
        }
    }
}

impl MovementParams {
    /// Returns movement parameters for a given ship type string.
    pub fn for_ship_type(ship_type: &str) -> Self {
        match ship_type {
            "sloop" => Self {
                acceleration: 150.0,
                deceleration: 35.0,
                brake_deceleration: 120.0,
                max_speed: 240.0,
                turn_rate: 3.2,
            },
            "galleon" => Self {
                acceleration: 90.0,
                deceleration: 20.0,
                brake_deceleration: 80.0,
                max_speed: 160.0,
                turn_rate: 1.8,
            },
            _ => Self::default(),
        }
    }
}

/// In-memory runtime state of an active ship in the world (P047).
///
/// Kept separate from the persistent database `Ship` model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuntimeShipState {
    /// Ship ID.
    pub ship_id: Uuid,
    /// Owning player profile ID.
    pub player_profile_id: Uuid,
    /// Ship display name.
    pub name: String,
    /// Ship type.
    pub ship_type: String,
    /// Current world position.
    pub position: WorldCoord,
    /// Current velocity vector (units/sec).
    pub velocity: WorldCoord,
    /// Facing angle in radians.
    pub rotation: f64,
    /// Latest pending movement input from the client.
    pub input: MovementInput,
    /// Movement parameters for this ship.
    pub params: MovementParams,
}

impl RuntimeShipState {
    /// Creates a new runtime ship state at the given position, velocity, and rotation.
    pub fn new(
        ship_id: Uuid,
        player_profile_id: Uuid,
        name: String,
        ship_type: String,
        position: WorldCoord,
        velocity: WorldCoord,
        rotation: f64,
    ) -> Self {
        let params = MovementParams::for_ship_type(&ship_type);
        Self {
            ship_id,
            player_profile_id,
            name,
            ship_type,
            position,
            velocity,
            rotation,
            input: MovementInput::default(),
            params,
        }
    }
}
