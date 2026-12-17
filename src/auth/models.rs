//! Authentication data models and error types.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Request payload for `POST /auth/register`.
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    /// User email address.
    pub email: String,
    /// Plaintext password (minimum 8 characters).
    pub password: String,
}

/// Response payload for `POST /auth/register`.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct RegisterResponse {
    /// Newly created user ID.
    pub id: Uuid,
    /// Normalized user email address.
    pub email: String,
}

/// Request payload for `POST /auth/login`.
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    /// User email address.
    pub email: String,
    /// Plaintext password.
    pub password: String,
}

/// Response payload for `POST /auth/login`.
#[derive(Debug, Serialize)]
pub struct LoginResponse {
    /// Bearer session token.
    pub token: String,
    /// UTC timestamp when the session expires.
    pub expires_at: DateTime<Utc>,
}

/// Authenticated user identity extracted from a valid session token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AuthenticatedUser {
    /// Authenticated user's ID.
    pub user_id: Uuid,
    /// Active session token.
    #[serde(skip_serializing)]
    pub session_token: String,
}

/// Error body returned as JSON for authentication failures.
#[derive(Debug, Serialize)]
struct AuthErrorBody {
    error: &'static str,
}

/// Errors that can occur during authentication operations.
#[derive(Debug, Error)]
pub enum AuthError {
    /// The provided email address is empty or malformed.
    #[error("invalid email address")]
    InvalidEmail,

    /// The provided password does not meet minimum requirements.
    #[error("password must be at least 8 characters long")]
    WeakPassword,

    /// An account with the given email already exists.
    #[error("email is already registered")]
    EmailAlreadyExists,

    /// Email or password is incorrect.
    #[error("invalid email or password")]
    InvalidCredentials,

    /// Missing, invalid, or expired session token.
    #[error("unauthorized")]
    Unauthorized,

    /// Internal password hashing failure.
    #[error("password hashing error: {0}")]
    PasswordHash(String),

    /// Internal database failure.
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl AuthError {
    /// Maps the error to an HTTP status code.
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::InvalidEmail | Self::WeakPassword | Self::EmailAlreadyExists => {
                StatusCode::BAD_REQUEST
            }
            Self::InvalidCredentials | Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::PasswordHash(_) | Self::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Returns a safe, client-facing error message.
    pub fn client_message(&self) -> &'static str {
        match self {
            Self::InvalidEmail => "invalid email address",
            Self::WeakPassword => "password must be at least 8 characters long",
            Self::EmailAlreadyExists => "email is already registered",
            Self::InvalidCredentials => "invalid email or password",
            Self::Unauthorized => "unauthorized",
            Self::PasswordHash(_) | Self::Database(_) => "internal server error",
        }
    }
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        if status.is_server_error() {
            tracing::error!("authentication internal error: {self}");
        }
        (
            status,
            Json(AuthErrorBody {
                error: self.client_message(),
            }),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_error_status_codes_match_spec() {
        assert_eq!(
            AuthError::InvalidEmail.status_code(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            AuthError::WeakPassword.status_code(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            AuthError::EmailAlreadyExists.status_code(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            AuthError::InvalidCredentials.status_code(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            AuthError::Unauthorized.status_code(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            AuthError::PasswordHash("secret".into()).status_code(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    #[test]
    fn internal_errors_do_not_leak_details_to_client() {
        let err = AuthError::PasswordHash("internal-salt-error".into());
        assert_eq!(err.client_message(), "internal server error");
    }
}
