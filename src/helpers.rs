//! Physical and mathematical constants used throughout Apollo exercises.
//!
//! These values match those used in the original AGC software.

use std::f64::consts::PI;

/// Gravitational constant * Earth mass (km³/s²)
/// Used for Earth orbit calculations
pub const MU_EARTH: f64 = 398600.4418;

/// Gravitational constant * Moon mass (km³/s²)
/// Used for lunar orbit calculations
pub const MU_MOON: f64 = 4902.8;

/// Earth's mean radius (km)
pub const EARTH_RADIUS: f64 = 6371.0;

/// Moon's mean radius (km)
pub const MOON_RADIUS: f64 = 1737.4;

/// Lunar surface gravity (m/s²)
pub const LUNAR_GRAVITY: f64 = 1.62;

/// Two times PI - commonly used in orbital mechanics
pub const TWO_PI: f64 = 2.0 * PI;

/// Degrees to radians conversion factor
pub const DEG_TO_RAD: f64 = PI / 180.0;

/// Radians to degrees conversion factor
pub const RAD_TO_DEG: f64 = 180.0 / PI;

/// Default convergence tolerance for iterative algorithms
/// Based on AGC's typical precision requirements
pub const DEFAULT_TOLERANCE: f64 = 1e-10;

/// Maximum iterations for Newton-Raphson and similar methods
/// Prevents infinite loops in edge cases
pub const MAX_ITERATIONS: usize = 100;

/// Small epsilon for floating point comparisons
pub const EPSILON: f64 = 1e-12;

/// Check if two f64 values are approximately equal
pub fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < EPSILON
}

/// Check if an f64 is approximately zero
pub fn is_zero(x: f64) -> bool {
    x.abs() < EPSILON
}

/// Normalize an angle to the range [0, 2π)
pub fn normalize_angle(angle: f64) -> f64 {
    let mut result = angle % TWO_PI;
    if result < 0.0 {
        result += TWO_PI;
    }
    result
}

/// Clamp a value to a range
pub fn clamp(value: f64, min: f64, max: f64) -> f64 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_angle() {
        assert!(approx_eq(normalize_angle(0.0), 0.0));
        assert!(approx_eq(normalize_angle(TWO_PI), 0.0));
        assert!(approx_eq(normalize_angle(-PI), PI));
        assert!(approx_eq(normalize_angle(3.0 * PI), PI));
    }

    #[test]
    fn test_approx_eq() {
        assert!(approx_eq(1.0, 1.0 + 1e-13));
        assert!(!approx_eq(1.0, 1.1));
    }

    #[test]
    fn test_clamp() {
        assert_eq!(clamp(5.0, 0.0, 10.0), 5.0);
        assert_eq!(clamp(-5.0, 0.0, 10.0), 0.0);
        assert_eq!(clamp(15.0, 0.0, 10.0), 10.0);
    }
}
