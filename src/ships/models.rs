//! Ship data models and error types (P036).

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Persistent ship record.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Ship {
    /// Ship ID.
    pub id: Uuid,
    /// Owning player profile ID.
    pub player_profile_id: Uuid,
    /// Ship display name.
    pub name: String,
    /// Ship class/type identifier.
    pub ship_type: String,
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
    /// Creation timestamp.
    pub created_at: DateTime<Utc>,
    /// Last update timestamp.
    pub updated_at: DateTime<Utc>,
}

/// Request payload for `POST /ships`.
#[derive(Debug, Deserialize)]
pub struct CreateShipRequest {
    /// Ship name (non-empty).
    pub name: String,
    /// Optional ship type (defaults to `"default"`).
    pub ship_type: Option<String>,
}

/// Request payload for `PATCH /ships/:id`.
#[derive(Debug, Deserialize)]
pub struct UpdateShipRequest {
    /// Optional new ship name.
    pub name: Option<String>,
    /// Optional new ship type.
    pub ship_type: Option<String>,
}

#[derive(Serialize)]
struct ShipErrorBody {
    error: &'static str,
}

/// Errors returned by ship management operations.
#[derive(Debug, Error)]
pub enum ShipError {
    /// Ship name is empty or invalid.
    #[error("ship name cannot be empty")]
    InvalidName,

    /// Ship was not found.
    #[error("ship not found")]
    NotFound,

    /// Ship belongs to another player.
    #[error("forbidden: you do not own this ship")]
    Forbidden,

    /// Authenticated user has no player profile.
    #[error("player profile not found")]
    PlayerNotFound,

    /// Internal database failure.
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl ShipError {
    /// Maps the error to an HTTP status code.
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::InvalidName => StatusCode::BAD_REQUEST,
            Self::NotFound | Self::PlayerNotFound => StatusCode::NOT_FOUND,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Returns a safe, client-facing error message.
    pub fn client_message(&self) -> &'static str {
        match self {
            Self::InvalidName => "ship name cannot be empty",
            Self::NotFound => "ship not found",
            Self::Forbidden => "forbidden",
            Self::PlayerNotFound => "player profile not found",
            Self::Database(_) => "internal server error",
        }
    }
}

impl IntoResponse for ShipError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        if status.is_server_error() {
            tracing::error!("ship management internal error: {self}");
        }
        (
            status,
            Json(ShipErrorBody {
                error: self.client_message(),
            }),
        )
            .into_response()
    }
}
