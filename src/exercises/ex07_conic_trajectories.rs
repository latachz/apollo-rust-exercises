//! Exercise 07: Conic Trajectories
//!
//! All orbits under gravity alone follow conic sections: circles, ellipses,
//! parabolas, or hyperbolas. Understanding these shapes is key to mission planning.
//!
//! # Your Mission
//!
//! Implement trajectory classification and time-of-flight calculations.
//!
//! # AGC Context
//!
//! From CONIC_SUBROUTINES.agc, the TIME-THETA routine computed the time
//! to travel between two true anomalies on a conic trajectory.

use super::ex01_vectors::Vector3D;
use super::ex04_orbital_elements::StateVector;
use crate::helpers::{TWO_PI, EPSILON};
use std::f64::consts::PI;

/// Types of conic trajectories.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrajectoryType {
    /// e = 0: Perfect circle
    Circular,
    /// 0 < e < 1: Closed elliptical orbit
    Elliptical,
    /// e = 1: Escape trajectory (limiting case)
    Parabolic,
    /// e > 1: Hyperbolic flyby trajectory
    Hyperbolic,
}

/// Parameters describing a conic trajectory.
#[derive(Debug, Clone, Copy)]
pub struct ConicTrajectory {
    /// Semi-major axis (km). Negative for hyperbolic trajectories.
    pub semi_major_axis: f64,
    /// Eccentricity (dimensionless)
    pub eccentricity: f64,
    /// Semi-latus rectum p = a(1-e²) for ellipse, or p = h²/μ
    pub semi_latus_rectum: f64,
    /// Gravitational parameter used (km³/s²)
    pub mu: f64,
}

impl ConicTrajectory {
    /// Create a new conic trajectory from orbital parameters.
    pub fn new(semi_major_axis: f64, eccentricity: f64, mu: f64) -> Self {
        let semi_latus_rectum = semi_major_axis * (1.0 - eccentricity * eccentricity);
        ConicTrajectory {
            semi_major_axis,
            eccentricity,
            semi_latus_rectum,
            mu,
        }
    }

    /// Create from state vector.
    pub fn from_state(state: &StateVector, mu: f64) -> Self {
        // TODO: Implement creation from state vector
        // Use energy and angular momentum to find a and e
        todo!("Implement from_state")
    }

    /// Classify this trajectory type.
    pub fn trajectory_type(&self) -> TrajectoryType {
        // TODO: Implement trajectory classification
        // Based on eccentricity value
        todo!("Implement trajectory_type")
    }

    /// Calculate the radius at a given true anomaly.
    ///
    /// # Arguments
    /// * `true_anomaly` - True anomaly in radians
    ///
    /// # Returns
    /// Radius at that point in the orbit
    pub fn radius_at_anomaly(&self, true_anomaly: f64) -> f64 {
        // TODO: Implement radius calculation
        // Formula: r = p / (1 + e*cos(ν))
        todo!("Implement radius_at_anomaly")
    }

    /// Calculate the velocity at a given radius.
    pub fn velocity_at_radius(&self, radius: f64) -> f64 {
        // TODO: Implement vis-viva equation
        // v² = μ(2/r - 1/a)
        todo!("Implement velocity_at_radius")
    }

    /// Calculate time of flight between two true anomalies.
    ///
    /// # AGC Context
    /// This is the TIME-THETA routine from CONIC_SUBROUTINES.agc
    ///
    /// # Arguments
    /// * `nu1` - Initial true anomaly (radians)
    /// * `nu2` - Final true anomaly (radians)
    ///
    /// # Returns
    /// Time of flight in seconds
    pub fn time_of_flight(&self, nu1: f64, nu2: f64) -> f64 {
        // TODO: Implement time of flight calculation
        //
        // For elliptical orbits:
        //   1. Convert true anomalies to eccentric anomalies
        //   2. Compute mean anomaly difference: ΔM = (E2 - e*sin(E2)) - (E1 - e*sin(E1))
        //   3. Time = ΔM / n where n = sqrt(μ/a³)
        //
        // Handle different trajectory types appropriately

        todo!("Implement time_of_flight")
    }

    /// Calculate the true anomaly at a given time after periapsis.
    pub fn true_anomaly_at_time(&self, time: f64) -> f64 {
        // TODO: Implement - this uses Kepler's equation
        todo!("Implement true_anomaly_at_time")
    }

    /// Check if a given true anomaly is valid for this trajectory.
    ///
    /// For hyperbolic trajectories, there's an asymptotic limit.
    pub fn is_valid_anomaly(&self, true_anomaly: f64) -> bool {
        // TODO: Implement validity check
        // For hyperbola, |ν| < acos(-1/e)
        todo!("Implement is_valid_anomaly")
    }

    /// Calculate the asymptotic true anomaly for hyperbolic trajectories.
    ///
    /// Returns None for non-hyperbolic trajectories.
    pub fn asymptotic_anomaly(&self) -> Option<f64> {
        // TODO: Implement for hyperbolic trajectories
        // ν_inf = acos(-1/e)
        todo!("Implement asymptotic_anomaly")
    }

    /// Calculate the flight path angle at a given true anomaly.
    ///
    /// The flight path angle is the angle between velocity and local horizontal.
    pub fn flight_path_angle(&self, true_anomaly: f64) -> f64 {
        // TODO: Implement flight path angle
        // tan(γ) = e*sin(ν) / (1 + e*cos(ν))
        todo!("Implement flight_path_angle")
    }
}

/// Compute the position vector at a given true anomaly.
///
/// Returns position in the perifocal coordinate system (orbital plane).
pub fn position_in_orbital_plane(conic: &ConicTrajectory, true_anomaly: f64) -> Vector3D {
    // TODO: Implement position calculation
    // In perifocal coordinates:
    //   x = r * cos(ν)
    //   y = r * sin(ν)
    //   z = 0
    todo!("Implement position_in_orbital_plane")
}

/// Compute the velocity vector at a given true anomaly.
///
/// Returns velocity in the perifocal coordinate system.
pub fn velocity_in_orbital_plane(conic: &ConicTrajectory, true_anomaly: f64) -> Vector3D {
    // TODO: Implement velocity calculation
    // In perifocal coordinates:
    //   vx = -sqrt(μ/p) * sin(ν)
    //   vy = sqrt(μ/p) * (e + cos(ν))
    //   vz = 0
    todo!("Implement velocity_in_orbital_plane")
}

/// Calculate the turn angle for a hyperbolic flyby.
///
/// # Arguments
/// * `eccentricity` - Hyperbolic eccentricity (must be > 1)
///
/// # Returns
/// Turn angle (deflection) in radians
pub fn hyperbolic_turn_angle(eccentricity: f64) -> Option<f64> {
    // TODO: Implement turn angle calculation
    // δ = 2 * asin(1/e)
    todo!("Implement hyperbolic_turn_angle")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helpers::MU_MOON;

    const EPSILON: f64 = 1e-6;

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < EPSILON
    }

    #[test]
    fn test_trajectory_type_circular() {
        let conic = ConicTrajectory::new(1837.4, 0.0, MU_MOON);
        assert_eq!(conic.trajectory_type(), TrajectoryType::Circular);
    }

    #[test]
    fn test_trajectory_type_elliptical() {
        let conic = ConicTrajectory::new(2000.0, 0.5, MU_MOON);
        assert_eq!(conic.trajectory_type(), TrajectoryType::Elliptical);
    }

    #[test]
    fn test_trajectory_type_parabolic() {
        let conic = ConicTrajectory::new(f64::INFINITY, 1.0, MU_MOON);
        assert_eq!(conic.trajectory_type(), TrajectoryType::Parabolic);
    }

    #[test]
    fn test_trajectory_type_hyperbolic() {
        let conic = ConicTrajectory::new(-2000.0, 1.5, MU_MOON);
        assert_eq!(conic.trajectory_type(), TrajectoryType::Hyperbolic);
    }

    #[test]
    fn test_radius_at_periapsis() {
        let a = 2000.0;
        let e = 0.2;
        let conic = ConicTrajectory::new(a, e, MU_MOON);

        // At periapsis (ν = 0), r = a(1-e)
        let r = conic.radius_at_anomaly(0.0);
        let expected = a * (1.0 - e);
        assert!(approx_eq(r, expected));
    }

    #[test]
    fn test_radius_at_apoapsis() {
        let a = 2000.0;
        let e = 0.2;
        let conic = ConicTrajectory::new(a, e, MU_MOON);

        // At apoapsis (ν = π), r = a(1+e)
        let r = conic.radius_at_anomaly(PI);
        let expected = a * (1.0 + e);
        assert!(approx_eq(r, expected));
    }

    #[test]
    fn test_velocity_circular() {
        let r = 1837.4;
        let conic = ConicTrajectory::new(r, 0.0, MU_MOON);
        let v = conic.velocity_at_radius(r);

        let expected = (MU_MOON / r).sqrt();
        assert!(approx_eq(v, expected));
    }

    #[test]
    fn test_time_of_flight_circular() {
        let r = 1837.4;
        let conic = ConicTrajectory::new(r, 0.0, MU_MOON);

        // Full orbit time
        let tof = conic.time_of_flight(0.0, TWO_PI);
        let period = TWO_PI * (r.powi(3) / MU_MOON).sqrt();

        assert!((tof - period).abs() < 1.0);  // Within 1 second
    }

    #[test]
    fn test_flight_path_angle_circular() {
        let conic = ConicTrajectory::new(1837.4, 0.0, MU_MOON);

        // Circular orbit: flight path angle is always 0
        assert!(approx_eq(conic.flight_path_angle(0.0), 0.0));
        assert!(approx_eq(conic.flight_path_angle(PI / 2.0), 0.0));
    }

    #[test]
    fn test_flight_path_angle_ellipse() {
        let conic = ConicTrajectory::new(2000.0, 0.3, MU_MOON);

        // At periapsis and apoapsis, γ = 0
        assert!(approx_eq(conic.flight_path_angle(0.0), 0.0));
        assert!(approx_eq(conic.flight_path_angle(PI), 0.0));

        // At ν = π/2, γ should be positive (ascending)
        assert!(conic.flight_path_angle(PI / 2.0) > 0.0);
    }

    #[test]
    fn test_hyperbolic_turn_angle() {
        // For e = 2, turn angle should be 2*asin(0.5) = π/3 = 60°
        let angle = hyperbolic_turn_angle(2.0).unwrap();
        let expected = 2.0 * (0.5_f64).asin();
        assert!(approx_eq(angle, expected));
    }
}
