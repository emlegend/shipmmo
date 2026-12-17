//! Authentication module (Phase 3).
//!
//! Provides password hashing (Argon2), user registration, login, session
//! management, authentication middleware/extractor, and HTTP handlers.

pub mod handlers;
pub mod middleware;
pub mod models;
pub mod password;
pub mod service;

use axum::{
    routing::{get, post},
    Router,
};
use sqlx::PgPool;

/// Builds the `/auth` router with registration, login, and logout endpoints.
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/register", post(handlers::register_handler))
        .route("/login", post(handlers::login_handler))
        .route("/logout", post(handlers::logout_handler))
        .route("/me", get(handlers::me_handler))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{extract::FromRequestParts, http::Request};

    #[tokio::test]
    async fn protected_routes_reject_missing_token_with_401() {
        let pool = PgPool::connect_lazy("postgres://postgres:postgres@127.0.0.1:5432/ship_mmo")
            .expect("lazy pool should construct");

        let (mut parts, _) = Request::builder().uri("/me").body(()).unwrap().into_parts();
        let err = models::AuthenticatedUser::from_request_parts(&mut parts, &pool)
            .await
            .unwrap_err();
        assert_eq!(err.status_code(), axum::http::StatusCode::UNAUTHORIZED);
    }
}
