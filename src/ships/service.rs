//! Ship management business logic (P037, P039, P040, P041, P042).

use sqlx::{postgres::PgRow, PgPool, Row};
use uuid::Uuid;

use super::models::{CreateShipRequest, Ship, ShipError, UpdateShipRequest};
use crate::players::{get_profile_by_user_id, PlayerError};

/// Maps a database row to a [`Ship`].
fn row_to_ship(row: &PgRow) -> Result<Ship, sqlx::Error> {
    Ok(Ship {
        id: row.try_get("id")?,
        player_profile_id: row.try_get("player_profile_id")?,
        name: row.try_get("name")?,
        ship_type: row.try_get("ship_type")?,
        pos_x: row.try_get("pos_x")?,
        pos_y: row.try_get("pos_y")?,
        vel_x: row.try_get("vel_x")?,
        vel_y: row.try_get("vel_y")?,
        rotation: row.try_get("rotation")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}

/// Validates and normalizes a ship name.
fn normalize_name(raw: &str) -> Result<String, ShipError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ShipError::InvalidName);
    }
    Ok(trimmed.to_string())
}

/// Resolves the player profile ID for a user.
async fn resolve_player_profile_id(pool: &PgPool, user_id: Uuid) -> Result<Uuid, ShipError> {
    match get_profile_by_user_id(pool, user_id).await {
        Ok(profile) => Ok(profile.id),
        Err(PlayerError::NotFound) => Err(ShipError::PlayerNotFound),
        Err(PlayerError::Database(err)) => Err(ShipError::Database(err)),
    }
}

/// Checks that `ship_player_profile_id` matches `owner_profile_id` (P039).
pub fn verify_ownership(
    ship_player_profile_id: Uuid,
    owner_profile_id: Uuid,
) -> Result<(), ShipError> {
    if ship_player_profile_id != owner_profile_id {
        return Err(ShipError::Forbidden);
    }
    Ok(())
}

/// Creates a new ship for the authenticated user's player profile (P037).
pub async fn create_ship(
    pool: &PgPool,
    user_id: Uuid,
    req: CreateShipRequest,
) -> Result<Ship, ShipError> {
    let player_profile_id = resolve_player_profile_id(pool, user_id).await?;
    let name = normalize_name(&req.name)?;
    let ship_type = req
        .ship_type
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("default")
        .to_string();

    let row = sqlx::query(
        "INSERT INTO ships (player_profile_id, name, ship_type)
         VALUES ($1, $2, $3)
         RETURNING id, player_profile_id, name, ship_type, pos_x, pos_y, vel_x, vel_y, rotation, created_at, updated_at",
    )
    .bind(player_profile_id)
    .bind(&name)
    .bind(&ship_type)
    .fetch_one(pool)
    .await?;

    Ok(row_to_ship(&row)?)
}

/// Lists all ships owned by the authenticated user (P040).
pub async fn list_ships(pool: &PgPool, user_id: Uuid) -> Result<Vec<Ship>, ShipError> {
    let player_profile_id = resolve_player_profile_id(pool, user_id).await?;

    let rows = sqlx::query(
        "SELECT id, player_profile_id, name, ship_type, pos_x, pos_y, vel_x, vel_y, rotation, created_at, updated_at
         FROM ships
         WHERE player_profile_id = $1
         ORDER BY created_at ASC",
    )
    .bind(player_profile_id)
    .fetch_all(pool)
    .await?;

    rows.iter()
        .map(row_to_ship)
        .collect::<Result<Vec<_>, _>>()
        .map_err(ShipError::Database)
}

/// Retrieves a single ship by ID, validating ownership (P039, P041).
pub async fn get_ship(pool: &PgPool, user_id: Uuid, ship_id: Uuid) -> Result<Ship, ShipError> {
    let player_profile_id = resolve_player_profile_id(pool, user_id).await?;

    let row = sqlx::query(
        "SELECT id, player_profile_id, name, ship_type, pos_x, pos_y, vel_x, vel_y, rotation, created_at, updated_at
         FROM ships
         WHERE id = $1",
    )
    .bind(ship_id)
    .fetch_optional(pool)
    .await?
    .ok_or(ShipError::NotFound)?;

    let ship = row_to_ship(&row)?;
    verify_ownership(ship.player_profile_id, player_profile_id)?;
    Ok(ship)
}

/// Updates ship metadata (`name`, `ship_type`) with ownership validation (P042).
pub async fn update_ship(
    pool: &PgPool,
    user_id: Uuid,
    ship_id: Uuid,
    req: UpdateShipRequest,
) -> Result<Ship, ShipError> {
    let existing = get_ship(pool, user_id, ship_id).await?;

    let new_name = match req.name {
        Some(ref name) => normalize_name(name)?,
        None => existing.name,
    };
    let new_type = req
        .ship_type
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or(existing.ship_type);

    let row = sqlx::query(
        "UPDATE ships
         SET name = $1, ship_type = $2, updated_at = now()
         WHERE id = $3
         RETURNING id, player_profile_id, name, ship_type, pos_x, pos_y, vel_x, vel_y, rotation, created_at, updated_at",
    )
    .bind(&new_name)
    .bind(&new_type)
    .bind(ship_id)
    .fetch_one(pool)
    .await?;

    Ok(row_to_ship(&row)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_ownership_allows_owner_and_rejects_other() {
        let owner = Uuid::new_v4();
        let other = Uuid::new_v4();
        assert!(verify_ownership(owner, owner).is_ok());
        assert!(matches!(
            verify_ownership(other, owner),
            Err(ShipError::Forbidden)
        ));
    }

    #[test]
    fn normalize_name_trims_and_rejects_empty() {
        assert_eq!(normalize_name("  Black Pearl  ").unwrap(), "Black Pearl");
        assert!(matches!(normalize_name("   "), Err(ShipError::InvalidName)));
    }
}
