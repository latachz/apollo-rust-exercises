//! Exercise 11: Gimbal Lock Avoidance
//!
//! Gimbal lock is a loss of one degree of freedom in a 3-gimbal system.
//! It nearly doomed Apollo 11 and forced a critical software workaround.
//!
//! # Your Mission
//!
//! Implement gimbal lock detection and representation switching.
//!
//! # AGC Context
//!
//! GIMBAL_LOCK_AVOIDANCE.agc was one of the most critical routines in the AGC.
//! When the middle gimbal approached 90°, the guidance could lose accuracy.

use super::ex01_vectors::Vector3D;
use super::ex02_matrices::Matrix3x3;
use super::ex10_quaternions::Quaternion;
use std::f64::consts::PI;

/// Attitude representation options.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AttitudeRepresentation {
    /// Euler angles (roll, pitch, yaw) - susceptible to gimbal lock
    EulerAngles,
    /// Quaternion - singularity-free
    Quaternion,
    /// Direction cosine matrix - singularity-free but larger
    DirectionCosineMatrix,
}

/// Gimbal angles for a 3-gimbal system.
#[derive(Debug, Clone, Copy)]
pub struct GimbalAngles {
    /// Inner gimbal angle (radians)
    pub inner: f64,
    /// Middle gimbal angle (radians)
    pub middle: f64,
    /// Outer gimbal angle (radians)
    pub outer: f64,
}

/// State machine for attitude representation.
#[derive(Debug, Clone)]
pub enum AttitudeState {
    /// Using Euler angles (normal operation)
    Normal {
        roll: f64,
        pitch: f64,
        yaw: f64,
    },
    /// Approaching gimbal lock - consider switching
    Warning {
        roll: f64,
        pitch: f64,
        yaw: f64,
        middle_gimbal_angle: f64,
    },
    /// In gimbal lock region - using quaternion
    GimbalLock {
        quaternion: Quaternion,
    },
}

impl GimbalAngles {
    pub fn new(inner: f64, middle: f64, outer: f64) -> Self {
        GimbalAngles { inner, middle, outer }
    }

    /// Check if the gimbal configuration is near gimbal lock.
    ///
    /// Gimbal lock occurs when the middle gimbal approaches ±90°.
    ///
    /// # Arguments
    /// * `threshold` - Angle from 90° that triggers warning (radians)
    ///
    /// # Returns
    /// true if within threshold of gimbal lock
    pub fn is_near_gimbal_lock(&self, threshold: f64) -> bool {
        // TODO: Implement gimbal lock detection
        // Lock occurs when |middle| approaches π/2
        todo!("Implement is_near_gimbal_lock")
    }

    /// Calculate the distance to gimbal lock.
    ///
    /// Returns the angle (in radians) from the current middle gimbal
    /// angle to the nearest gimbal lock position (±90°).
    pub fn distance_to_gimbal_lock(&self) -> f64 {
        // TODO: Implement distance calculation
        todo!("Implement distance_to_gimbal_lock")
    }

    /// Convert gimbal angles to a rotation matrix.
    pub fn to_matrix(&self) -> Matrix3x3 {
        // TODO: Implement gimbal to matrix conversion
        // Apply rotations in sequence: outer * middle * inner
        todo!("Implement to_matrix")
    }

    /// Convert gimbal angles to a quaternion.
    pub fn to_quaternion(&self) -> Quaternion {
        // TODO: Implement gimbal to quaternion conversion
        todo!("Implement to_quaternion")
    }
}

impl AttitudeState {
    /// Create an initial attitude state from Euler angles.
    pub fn from_euler(roll: f64, pitch: f64, yaw: f64) -> Self {
        AttitudeState::Normal { roll, pitch, yaw }
    }

    /// Create an attitude state from a quaternion.
    pub fn from_quaternion(q: Quaternion) -> Self {
        AttitudeState::GimbalLock { quaternion: q }
    }

    /// Update the attitude state, checking for gimbal lock.
    ///
    /// # Arguments
    /// * `warning_threshold` - Angle to gimbal lock for warning (radians)
    /// * `lock_threshold` - Angle to gimbal lock for switching (radians)
    pub fn update(&mut self, warning_threshold: f64, lock_threshold: f64) {
        // TODO: Implement state machine transitions
        //
        // Normal -> Warning when middle gimbal approaches lock
        // Warning -> GimbalLock when too close
        // GimbalLock -> Warning when leaving lock region
        // Warning -> Normal when far from lock
        todo!("Implement state machine update")
    }

    /// Get the current attitude as a quaternion.
    pub fn as_quaternion(&self) -> Quaternion {
        // TODO: Implement conversion to quaternion
        match self {
            AttitudeState::Normal { roll, pitch, yaw } => {
                todo!("Convert Euler to quaternion")
            }
            AttitudeState::Warning { roll, pitch, yaw, .. } => {
                todo!("Convert Euler to quaternion")
            }
            AttitudeState::GimbalLock { quaternion } => *quaternion,
        }
    }

    /// Get the current attitude as Euler angles (may be inaccurate in gimbal lock).
    pub fn as_euler(&self) -> (f64, f64, f64) {
        // TODO: Implement conversion to Euler
        todo!("Implement as_euler")
    }

    /// Get the current representation being used.
    pub fn current_representation(&self) -> AttitudeRepresentation {
        match self {
            AttitudeState::Normal { .. } => AttitudeRepresentation::EulerAngles,
            AttitudeState::Warning { .. } => AttitudeRepresentation::EulerAngles,
            AttitudeState::GimbalLock { .. } => AttitudeRepresentation::Quaternion,
        }
    }

    /// Check if currently in gimbal lock avoidance mode.
    pub fn is_in_gimbal_lock(&self) -> bool {
        matches!(self, AttitudeState::GimbalLock { .. })
    }
}

/// Calculate the gimbal lock susceptibility of Euler angles.
///
/// Returns a value from 0 (no susceptibility) to 1 (full gimbal lock).
pub fn gimbal_lock_susceptibility(pitch: f64) -> f64 {
    // TODO: Implement susceptibility calculation
    // Susceptibility increases as |pitch| approaches π/2
    todo!("Implement gimbal_lock_susceptibility")
}

/// Apply a rotation to an attitude, handling representation appropriately.
pub fn apply_rotation(state: &AttitudeState, rotation: &Quaternion) -> AttitudeState {
    // TODO: Implement rotation application
    //
    // 1. Convert current attitude to quaternion
    // 2. Apply rotation
    // 3. Check if result is in/out of gimbal lock region
    // 4. Return appropriate state
    todo!("Implement apply_rotation")
}

/// Calculate the rotation between two attitudes.
pub fn rotation_between(from: &AttitudeState, to: &AttitudeState) -> Quaternion {
    // TODO: Implement rotation calculation
    // q_rotation = q_to * q_from^-1
    todo!("Implement rotation_between")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f64 = 1e-10;

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < EPSILON
    }

    #[test]
    fn test_gimbal_lock_detection_not_locked() {
        let gimbals = GimbalAngles::new(0.0, 0.0, 0.0);  // All zeros
        assert!(!gimbals.is_near_gimbal_lock(0.1));
    }

    #[test]
    fn test_gimbal_lock_detection_at_lock() {
        let gimbals = GimbalAngles::new(0.0, PI / 2.0, 0.0);  // Middle at 90°
        assert!(gimbals.is_near_gimbal_lock(0.1));
    }

    #[test]
    fn test_gimbal_lock_detection_near_lock() {
        let gimbals = GimbalAngles::new(0.0, PI / 2.0 - 0.05, 0.0);  // 87°
        assert!(gimbals.is_near_gimbal_lock(0.1));  // Within 0.1 rad (~5.7°)
        assert!(!gimbals.is_near_gimbal_lock(0.01));  // Not within 0.01 rad
    }

    #[test]
    fn test_distance_to_gimbal_lock() {
        let gimbals = GimbalAngles::new(0.0, 0.0, 0.0);
        let distance = gimbals.distance_to_gimbal_lock();
        assert!(approx_eq(distance, PI / 2.0));  // 90° away

        let gimbals = GimbalAngles::new(0.0, PI / 4.0, 0.0);  // 45°
        let distance = gimbals.distance_to_gimbal_lock();
        assert!(approx_eq(distance, PI / 4.0));  // 45° away
    }

    #[test]
    fn test_state_transition_to_warning() {
        let mut state = AttitudeState::from_euler(0.0, 1.4, 0.0);  // Pitch ~80°

        // Should transition to warning (threshold at 0.2 rad from 90°)
        state.update(0.2, 0.05);

        match state {
            AttitudeState::Warning { .. } => {}
            _ => panic!("Expected Warning state"),
        }
    }

    #[test]
    fn test_state_transition_to_lock() {
        let mut state = AttitudeState::from_euler(0.0, 1.55, 0.0);  // Pitch ~89°

        // Should transition to gimbal lock (threshold at 0.05 rad)
        state.update(0.2, 0.05);

        match state {
            AttitudeState::GimbalLock { .. } => {}
            _ => panic!("Expected GimbalLock state"),
        }
    }

    #[test]
    fn test_susceptibility_zero_pitch() {
        let susc = gimbal_lock_susceptibility(0.0);
        assert!(susc < 0.1);  // Low susceptibility at zero pitch
    }

    #[test]
    fn test_susceptibility_high_pitch() {
        let susc = gimbal_lock_susceptibility(1.5);  // ~86°
        assert!(susc > 0.9);  // High susceptibility near 90°
    }

    #[test]
    fn test_quaternion_roundtrip() {
        let state = AttitudeState::from_euler(0.1, 0.2, 0.3);
        let q = state.as_quaternion();
        let (roll, pitch, yaw) = Quaternion::to_euler(&q);

        assert!(approx_eq(roll, 0.1));
        assert!(approx_eq(pitch, 0.2));
        assert!(approx_eq(yaw, 0.3));
    }
}
