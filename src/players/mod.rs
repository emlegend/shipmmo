//! Player profile management module (P034, P035).

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{PgPool, Row};
use thiserror::Error;
use uuid::Uuid;

use crate::auth::models::AuthenticatedUser;

/// Persistent player profile linked to a user account.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PlayerProfile {
    /// Player profile ID.
    pub id: Uuid,
    /// Owning user ID.
    pub user_id: Uuid,
    /// Display name.
    pub name: String,
    /// Creation timestamp.
    pub created_at: DateTime<Utc>,
}

/// Errors returned by player profile operations.
#[derive(Debug, Error)]
pub enum PlayerError {
    /// No player profile exists for the authenticated user.
    #[error("player profile not found")]
    NotFound,

    /// Internal database failure.
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

#[derive(Serialize)]
struct PlayerErrorBody {
    error: &'static str,
}

impl PlayerError {
    /// Maps the error to an HTTP status code.
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Returns a safe, client-facing error message.
    pub fn client_message(&self) -> &'static str {
        match self {
            Self::NotFound => "player profile not found",
            Self::Database(_) => "internal server error",
        }
    }
}

impl IntoResponse for PlayerError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        if status.is_server_error() {
            tracing::error!("player profile internal error: {self}");
        }
        (
            status,
            Json(PlayerErrorBody {
                error: self.client_message(),
            }),
        )
            .into_response()
    }
}

/// Retrieves the player profile for the given `user_id` (P034).
pub async fn get_profile_by_user_id(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<PlayerProfile, PlayerError> {
    let row =
        sqlx::query("SELECT id, user_id, name, created_at FROM player_profiles WHERE user_id = $1")
            .bind(user_id)
            .fetch_optional(pool)
            .await?
            .ok_or(PlayerError::NotFound)?;

    Ok(PlayerProfile {
        id: row.try_get("id")?,
        user_id: row.try_get("user_id")?,
        name: row.try_get("name")?,
        created_at: row.try_get("created_at")?,
    })
}

/// `GET /players/me` (P035).
///
/// Returns the authenticated user's player profile.
pub async fn get_me_handler(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<Json<PlayerProfile>, PlayerError> {
    let profile = get_profile_by_user_id(&pool, user.user_id).await?;
    Ok(Json(profile))
}

/// Builds the `/players` router.
pub fn router() -> Router<PgPool> {
    Router::new().route("/me", get(get_me_handler))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_error_status_codes_and_messages() {
        assert_eq!(PlayerError::NotFound.status_code(), StatusCode::NOT_FOUND);
        assert_eq!(
            PlayerError::NotFound.client_message(),
            "player profile not found"
        );
    }
}
