//! HTTP handlers for authentication endpoints (P025, P028, P031).

use axum::{extract::State, http::StatusCode, Json};
use sqlx::PgPool;

use super::{
    models::{
        AuthError, AuthenticatedUser, LoginRequest, LoginResponse, RegisterRequest,
        RegisterResponse,
    },
    service,
};

/// `POST /auth/register` (P025).
///
/// Creates a new user account and returns `201 Created` with the user ID
/// and normalized email, or `400 Bad Request` on invalid input or duplicate email.
pub async fn register_handler(
    State(pool): State<PgPool>,
    Json(req): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<RegisterResponse>), AuthError> {
    let user = service::register_user(&pool, req).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

/// `POST /auth/login` (P028).
///
/// Verifies credentials and returns `200 OK` with a Bearer session token,
/// or `401 Unauthorized` if credentials are invalid.
pub async fn login_handler(
    State(pool): State<PgPool>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AuthError> {
    let session = service::login_user(&pool, req).await?;
    Ok(Json(session))
}

/// `POST /auth/logout` (P031).
///
/// Invalidates the caller's active session token and returns `204 No Content`.
pub async fn logout_handler(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<StatusCode, AuthError> {
    service::logout_user(&pool, &user.session_token).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /auth/me` (protected route for verifying session authentication).
pub async fn me_handler(user: AuthenticatedUser) -> Json<AuthenticatedUser> {
    Json(user)
}
