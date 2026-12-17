//! 2D world coordinates (P046).

use std::ops::{Add, AddAssign, Sub};

use serde::{Deserialize, Serialize};

/// 2D world coordinate in world units.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldCoord {
    /// Horizontal position.
    pub x: f64,
    /// Vertical position.
    pub y: f64,
}

impl WorldCoord {
    /// Creates a new 2D coordinate.
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Returns the Euclidean distance to another coordinate.
    pub fn distance_to(self, other: Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    /// Returns the length (magnitude) of this vector.
    pub fn magnitude(self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

impl Add for WorldCoord {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl AddAssign for WorldCoord {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Sub for WorldCoord {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coord_arithmetic_and_distance() {
        let a = WorldCoord::new(3.0, 4.0);
        let b = WorldCoord::new(0.0, 0.0);
        assert!((a.distance_to(b) - 5.0).abs() < 1e-9);
        assert_eq!(a + WorldCoord::new(1.0, 2.0), WorldCoord::new(4.0, 6.0));
        assert_eq!(a - WorldCoord::new(1.0, 1.0), WorldCoord::new(2.0, 3.0));
    }
}
