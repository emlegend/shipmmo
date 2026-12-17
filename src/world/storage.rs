//! Thread-safe in-memory world storage (P048, P049, P050, P051, P052).

use std::sync::Arc;

use dashmap::DashMap;
use uuid::Uuid;

use super::state::{MovementInput, RuntimeShipState};

/// Thread-safe in-memory storage for all active ships in the shared world.
#[derive(Debug, Clone, Default)]
pub struct WorldState {
    ships: Arc<DashMap<Uuid, RuntimeShipState>>,
}

impl WorldState {
    /// Creates an empty world state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a ship to the world (P049).
    pub fn add_ship(&self, ship: RuntimeShipState) {
        self.ships.insert(ship.ship_id, ship);
    }

    /// Removes a ship from the world, returning its last state if present (P050).
    pub fn remove_ship(&self, ship_id: Uuid) -> Option<RuntimeShipState> {
        self.ships.remove(&ship_id).map(|(_, ship)| ship)
    }

    /// Retrieves a snapshot of a ship's current runtime state (P051).
    pub fn get_ship(&self, ship_id: Uuid) -> Option<RuntimeShipState> {
        self.ships.get(&ship_id).map(|entry| entry.value().clone())
    }

    /// Updates the pending movement input for a ship.
    pub fn set_input(&self, ship_id: Uuid, input: MovementInput) -> bool {
        if let Some(mut entry) = self.ships.get_mut(&ship_id) {
            entry.input = input;
            true
        } else {
            false
        }
    }

    /// Returns the number of active ships in the world.
    pub fn ship_count(&self) -> usize {
        self.ships.len()
    }

    /// Returns a snapshot of all active ships in the world.
    pub fn all_ships(&self) -> Vec<RuntimeShipState> {
        self.ships.iter().map(|e| e.value().clone()).collect()
    }

    /// Applies a mutating function to every ship in the world.
    pub fn for_each_ship_mut<F>(&self, mut f: F)
    where
        F: FnMut(&mut RuntimeShipState),
    {
        for mut entry in self.ships.iter_mut() {
            f(entry.value_mut());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::coords::WorldCoord;

    fn sample_ship(ship_id: Uuid) -> RuntimeShipState {
        RuntimeShipState::new(
            ship_id,
            Uuid::new_v4(),
            "Sloop".into(),
            "default".into(),
            WorldCoord::new(10.0, 20.0),
            WorldCoord::default(),
            0.0,
        )
    }

    #[test]
    fn add_get_and_remove_ship() {
        let world = WorldState::new();
        let id = Uuid::new_v4();
        let ship = sample_ship(id);

        world.add_ship(ship.clone());
        assert_eq!(world.ship_count(), 1);
        assert_eq!(world.get_ship(id), Some(ship.clone()));

        let removed = world.remove_ship(id);
        assert_eq!(removed, Some(ship));
        assert_eq!(world.ship_count(), 0);
        assert_eq!(world.get_ship(id), None);
    }

    #[test]
    fn set_input_updates_existing_ship() {
        let world = WorldState::new();
        let id = Uuid::new_v4();
        world.add_ship(sample_ship(id));

        let input = MovementInput {
            thrust: true,
            brake: false,
            turn_left: true,
            turn_right: false,
        };
        assert!(world.set_input(id, input));
        assert_eq!(world.get_ship(id).unwrap().input, input);
        assert!(!world.set_input(Uuid::new_v4(), input));
    }
}
