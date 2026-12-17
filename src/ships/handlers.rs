//! HTTP handlers for ship management endpoints (P038, P040, P041, P042).

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    models::{CreateShipRequest, Ship, ShipError, UpdateShipRequest},
    service,
};
use crate::auth::models::AuthenticatedUser;

/// `POST /ships` (P038).
pub async fn create_ship_handler(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Json(req): Json<CreateShipRequest>,
) -> Result<(StatusCode, Json<Ship>), ShipError> {
    let ship = service::create_ship(&pool, user.user_id, req).await?;
    Ok((StatusCode::CREATED, Json(ship)))
}

/// `GET /ships` (P040).
pub async fn list_ships_handler(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<Json<Vec<Ship>>, ShipError> {
    let ships = service::list_ships(&pool, user.user_id).await?;
    Ok(Json(ships))
}

/// `GET /ships/:id` (P041).
pub async fn get_ship_handler(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(ship_id): Path<Uuid>,
) -> Result<Json<Ship>, ShipError> {
    let ship = service::get_ship(&pool, user.user_id, ship_id).await?;
    Ok(Json(ship))
}

/// `PATCH /ships/:id` (P042).
pub async fn update_ship_handler(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(ship_id): Path<Uuid>,
    Json(req): Json<UpdateShipRequest>,
) -> Result<Json<Ship>, ShipError> {
    let ship = service::update_ship(&pool, user.user_id, ship_id, req).await?;
    Ok(Json(ship))
}
