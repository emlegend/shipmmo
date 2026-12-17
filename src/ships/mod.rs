//! Ship management module (Phase 4).

pub mod handlers;
pub mod models;
pub mod service;

use axum::{
    routing::{get, post},
    Router,
};
use sqlx::PgPool;

/// Builds the `/ships` router.
pub fn router() -> Router<PgPool> {
    Router::new()
        .route(
            "/",
            post(handlers::create_ship_handler).get(handlers::list_ships_handler),
        )
        .route(
            "/:id",
            get(handlers::get_ship_handler).patch(handlers::update_ship_handler),
        )
}

#[cfg(test)]
mod tests {
    use super::models::ShipError;
    use axum::http::StatusCode;

    #[test]
    fn ship_error_status_codes_match_spec() {
        assert_eq!(
            ShipError::InvalidName.status_code(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(ShipError::NotFound.status_code(), StatusCode::NOT_FOUND);
        assert_eq!(
            ShipError::PlayerNotFound.status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(ShipError::Forbidden.status_code(), StatusCode::FORBIDDEN);
        assert_eq!(ShipError::Forbidden.client_message(), "forbidden");
    }
}
