//! Nearby-player visibility filtering (P076).

use crate::world::{RuntimeShipState, WorldCoord};

use super::messages::ShipSnapshotDto;

/// Default visibility radius in world units.
pub const DEFAULT_VISIBILITY_RADIUS: f64 = 2000.0;

/// Filters `all_ships` to those within `radius` of `center`.
pub fn nearby_ships(
    center: WorldCoord,
    all_ships: &[RuntimeShipState],
    radius: f64,
) -> Vec<ShipSnapshotDto> {
    let radius_sq = radius * radius;
    all_ships
        .iter()
        .filter(|ship| {
            let dx = ship.position.x - center.x;
            let dy = ship.position.y - center.y;
            dx * dx + dy * dy <= radius_sq
        })
        .map(ShipSnapshotDto::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn ship_at(x: f64, y: f64) -> RuntimeShipState {
        RuntimeShipState::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            "Ship".into(),
            "default".into(),
            WorldCoord::new(x, y),
            WorldCoord::default(),
            0.0,
        )
    }

    #[test]
    fn nearby_ships_filters_by_radius() {
        let center = WorldCoord::new(0.0, 0.0);
        let near = ship_at(100.0, 100.0);
        let far = ship_at(5000.0, 0.0);
        let result = nearby_ships(center, &[near.clone(), far], DEFAULT_VISIBILITY_RADIUS);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].ship_id, near.ship_id);
    }
}
