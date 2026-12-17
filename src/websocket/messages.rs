//! WebSocket JSON message types (P069, P070).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::world::{MovementInput, RuntimeShipState, WorldCoord};

/// Messages sent from the browser client to the server (P069).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    /// Movement input update for the player's active ship.
    Input {
        /// Forward thrust active.
        #[serde(default)]
        thrust: bool,
        /// Braking active.
        #[serde(default)]
        brake: bool,
        /// Turn left active.
        #[serde(default)]
        turn_left: bool,
        /// Turn right active.
        #[serde(default)]
        turn_right: bool,
    },
    /// Keep-alive ping.
    Ping,
}

impl ClientMessage {
    /// Converts an `Input` message into [`MovementInput`].
    pub fn to_movement_input(&self) -> Option<MovementInput> {
        match *self {
            Self::Input {
                thrust,
                brake,
                turn_left,
                turn_right,
            } => Some(MovementInput {
                thrust,
                brake,
                turn_left,
                turn_right,
            }),
            Self::Ping => None,
        }
    }
}

/// Compact ship state sent to clients in world updates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShipSnapshotDto {
    /// Ship ID.
    pub ship_id: Uuid,
    /// Ship display name.
    pub name: String,
    /// Ship type.
    pub ship_type: String,
    /// World X coordinate.
    pub x: f64,
    /// World Y coordinate.
    pub y: f64,
    /// Velocity X component.
    pub vx: f64,
    /// Velocity Y component.
    pub vy: f64,
    /// Facing angle in radians.
    pub rotation: f64,
}

impl From<&RuntimeShipState> for ShipSnapshotDto {
    fn from(ship: &RuntimeShipState) -> Self {
        Self {
            ship_id: ship.ship_id,
            name: ship.name.clone(),
            ship_type: ship.ship_type.clone(),
            x: ship.position.x,
            y: ship.position.y,
            vx: ship.velocity.x,
            vy: ship.velocity.y,
            rotation: ship.rotation,
        }
    }
}

/// Messages sent from the server to connected clients (P070).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    /// Initial handshake confirmation with the player's ship state.
    Welcome {
        /// Active ship ID.
        ship_id: Uuid,
        /// Initial position.
        position: WorldCoord,
        /// Initial rotation.
        rotation: f64,
    },
    /// Periodic world state update containing nearby ships.
    WorldState {
        /// Nearby ships visible to the player.
        ships: Vec<ShipSnapshotDto>,
    },
    /// Response to `ClientMessage::Ping`.
    Pong,
    /// Non-fatal protocol error.
    Error {
        /// Human-readable error message.
        message: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_input_deserializes_from_json() {
        let json = r#"{"type":"input","thrust":true,"turn_left":true}"#;
        let msg: ClientMessage = serde_json::from_str(json).unwrap();
        assert_eq!(
            msg.to_movement_input(),
            Some(MovementInput {
                thrust: true,
                brake: false,
                turn_left: true,
                turn_right: false,
            })
        );
    }

    #[test]
    fn server_pong_serializes_to_json() {
        let json = serde_json::to_string(&ServerMessage::Pong).unwrap();
        assert_eq!(json, r#"{"type":"pong"}"#);
    }
}
