//! In-memory world state and ship movement simulation (Phases 5 and 6).

pub mod coords;
pub mod movement;
pub mod state;
pub mod storage;

pub use coords::WorldCoord;
pub use movement::{run_simulation_loop, step_ship, step_world, TICK_DT_SECS, TICK_RATE_HZ};
pub use state::{MovementInput, MovementParams, RuntimeShipState};
pub use storage::WorldState;
