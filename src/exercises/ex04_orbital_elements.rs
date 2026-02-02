//! Exercise 04: Orbital Elements
//!
//! Orbital elements describe the shape and orientation of an orbit.
//! From a position and velocity, we can compute these fundamental parameters.
//!
//! # Your Mission
//!
//! Compute orbital elements from a state vector (position + velocity).
//!
//! # AGC Context
//!
//! From CONIC_SUBROUTINES.agc, the APSIDES routine computed periapsis and
//! apoapsis from state vectors. These values told astronauts their closest
//! and farthest points from the Moon.

use super::ex01_vectors::Vector3D;
use crate::helpers::{MU_MOON, EPSILON};

/// Classical orbital elements describing a Keplerian orbit.
#[derive(Debug, Clone, Copy)]
pub struct OrbitalElements {
    /// Semi-major axis (km) - half the longest diameter of the ellipse
    pub semi_major_axis: f64,
    /// Eccentricity (dimensionless) - 0 = circle, 0-1 = ellipse, 1 = parabola, >1 = hyperbola
    pub eccentricity: f64,
    /// Inclination (radians) - angle between orbit plane and reference plane
    pub inclination: f64,
    /// Right ascension of ascending node (radians) - where orbit crosses reference plane going north
    pub raan: f64,
    /// Argument of periapsis (radians) - angle from ascending node to periapsis
    pub arg_periapsis: f64,
    /// True anomaly (radians) - current angular position in orbit
    pub true_anomaly: f64,
}

/// State vector: position and velocity at a given instant.
#[derive(Debug, Clone, Copy)]
pub struct StateVector {
    /// Position vector (km)
    pub position: Vector3D,
    /// Velocity vector (km/s)
    pub velocity: Vector3D,
}

impl StateVector {
    pub fn new(position: Vector3D, velocity: Vector3D) -> Self {
        StateVector { position, velocity }
    }
}

impl OrbitalElements {
    /// Calculate the periapsis radius (closest approach).
    ///
    /// # AGC Usage
    /// Displayed to crew as "PERI" - critical for knowing minimum altitude.
    pub fn periapsis(&self) -> f64 {
        // TODO: Implement periapsis calculation
        // Formula: rp = a * (1 - e)
        todo!("Implement periapsis")
    }

    /// Calculate the apoapsis radius (farthest point).
    ///
    /// For parabolic or hyperbolic orbits, returns infinity.
    ///
    /// # AGC Usage
    /// Displayed to crew as "APO" - important for transfer orbit planning.
    pub fn apoapsis(&self) -> f64 {
        // TODO: Implement apoapsis calculation
        // Formula: ra = a * (1 + e)
        // For e >= 1, the apoapsis is infinite
        todo!("Implement apoapsis")
    }

    /// Calculate the orbital period.
    ///
    /// # Arguments
    /// * `mu` - Gravitational parameter (km³/s²)
    ///
    /// # Returns
    /// Period in seconds, or infinity for non-closed orbits (e >= 1)
    pub fn period(&self, mu: f64) -> f64 {
        // TODO: Implement period calculation
        // Formula: T = 2π * sqrt(a³/μ)
        // Only valid for elliptical orbits (e < 1)
        todo!("Implement period")
    }

    /// Calculate the specific orbital energy.
    ///
    /// Negative for bound orbits, zero for parabolic, positive for hyperbolic.
    pub fn specific_energy(&self, mu: f64) -> f64 {
        // TODO: Implement specific energy
        // Formula: ε = -μ / (2a)
        todo!("Implement specific_energy")
    }

    /// Check if this is a valid closed (elliptical) orbit.
    pub fn is_closed(&self) -> bool {
        self.eccentricity < 1.0 && self.semi_major_axis > 0.0
    }

    /// Check if this orbit would impact the surface.
    ///
    /// # Arguments
    /// * `body_radius` - Radius of the central body (km)
    pub fn impacts_surface(&self, body_radius: f64) -> bool {
        self.periapsis() < body_radius
    }
}

/// Compute orbital elements from a state vector.
///
/// # Arguments
/// * `state` - Position and velocity
/// * `mu` - Gravitational parameter of central body (km³/s²)
///
/// # AGC Context
/// This is essentially what CONIC_SUBROUTINES.agc did - convert state vectors
/// to orbital parameters for display and guidance calculations.
pub fn state_to_elements(state: &StateVector, mu: f64) -> OrbitalElements {
    // TODO: Implement state vector to orbital elements conversion
    //
    // Steps:
    // 1. Compute orbital angular momentum: h = r × v
    // 2. Compute eccentricity vector: e_vec = (v × h)/μ - r/|r|
    // 3. Compute node vector: n = k × h (where k is unit Z)
    // 4. Semi-major axis: a = -μ / (2ε) where ε = v²/2 - μ/|r|
    // 5. Eccentricity: e = |e_vec|
    // 6. Inclination: i = acos(h_z / |h|)
    // 7. RAAN: Ω = acos(n_x / |n|), adjust for n_y
    // 8. Argument of periapsis: ω = acos(n · e_vec / (|n| |e_vec|))
    // 9. True anomaly: ν = acos(e_vec · r / (|e_vec| |r|))
    //
    // Handle edge cases: circular orbit (e ≈ 0), equatorial orbit (i ≈ 0)

    todo!("Implement state_to_elements")
}

/// Compute state vector from orbital elements.
///
/// # Arguments
/// * `elements` - Orbital elements
/// * `mu` - Gravitational parameter of central body (km³/s²)
pub fn elements_to_state(elements: &OrbitalElements, mu: f64) -> StateVector {
    // TODO: Implement orbital elements to state vector conversion
    //
    // Steps:
    // 1. Compute position in perifocal frame
    // 2. Compute velocity in perifocal frame
    // 3. Rotate to inertial frame using Ω, i, ω

    todo!("Implement elements_to_state")
}

/// Calculate the velocity at a given radius in an orbit.
///
/// Uses the vis-viva equation.
///
/// # Arguments
/// * `r` - Current radius (km)
/// * `a` - Semi-major axis (km)
/// * `mu` - Gravitational parameter (km³/s²)
pub fn vis_viva_velocity(r: f64, a: f64, mu: f64) -> f64 {
    // TODO: Implement vis-viva equation
    // Formula: v = sqrt(μ * (2/r - 1/a))
    todo!("Implement vis_viva_velocity")
}

/// Calculate circular orbit velocity at a given radius.
pub fn circular_velocity(r: f64, mu: f64) -> f64 {
    // TODO: Implement circular velocity
    // Formula: v_circ = sqrt(μ/r)
    todo!("Implement circular_velocity")
}

/// Calculate escape velocity at a given radius.
pub fn escape_velocity(r: f64, mu: f64) -> f64 {
    // TODO: Implement escape velocity
    // Formula: v_esc = sqrt(2μ/r)
    todo!("Implement escape_velocity")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    const EPSILON: f64 = 1e-6;

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < EPSILON || (a - b).abs() / a.abs().max(b.abs()) < EPSILON
    }

    #[test]
    fn test_periapsis_circular() {
        let elements = OrbitalElements {
            semi_major_axis: 1837.4,  // 100 km altitude circular
            eccentricity: 0.0,
            inclination: 0.0,
            raan: 0.0,
            arg_periapsis: 0.0,
            true_anomaly: 0.0,
        };
        assert!(approx_eq(elements.periapsis(), 1837.4));
    }

    #[test]
    fn test_apoapsis_circular() {
        let elements = OrbitalElements {
            semi_major_axis: 1837.4,
            eccentricity: 0.0,
            inclination: 0.0,
            raan: 0.0,
            arg_periapsis: 0.0,
            true_anomaly: 0.0,
        };
        assert!(approx_eq(elements.apoapsis(), 1837.4));
    }

    #[test]
    fn test_periapsis_elliptical() {
        let elements = OrbitalElements {
            semi_major_axis: 2000.0,
            eccentricity: 0.1,
            inclination: 0.0,
            raan: 0.0,
            arg_periapsis: 0.0,
            true_anomaly: 0.0,
        };
        // rp = a(1-e) = 2000 * 0.9 = 1800
        assert!(approx_eq(elements.periapsis(), 1800.0));
    }

    #[test]
    fn test_apoapsis_elliptical() {
        let elements = OrbitalElements {
            semi_major_axis: 2000.0,
            eccentricity: 0.1,
            inclination: 0.0,
            raan: 0.0,
            arg_periapsis: 0.0,
            true_anomaly: 0.0,
        };
        // ra = a(1+e) = 2000 * 1.1 = 2200
        assert!(approx_eq(elements.apoapsis(), 2200.0));
    }

    #[test]
    fn test_period() {
        let elements = OrbitalElements {
            semi_major_axis: 1837.4,
            eccentricity: 0.0,
            inclination: 0.0,
            raan: 0.0,
            arg_periapsis: 0.0,
            true_anomaly: 0.0,
        };
        // T = 2π * sqrt(a³/μ) ≈ 7080 seconds for 100km lunar orbit
        let period = elements.period(MU_MOON);
        assert!(period > 7000.0 && period < 7200.0);
    }

    #[test]
    fn test_circular_velocity() {
        // At 100 km altitude, v_circ ≈ 1.63 km/s
        let v = circular_velocity(1837.4, MU_MOON);
        assert!(v > 1.6 && v < 1.7);
    }

    #[test]
    fn test_escape_velocity() {
        // Escape velocity = sqrt(2) * circular velocity
        let v_circ = circular_velocity(1837.4, MU_MOON);
        let v_esc = escape_velocity(1837.4, MU_MOON);
        assert!(approx_eq(v_esc, v_circ * 2.0_f64.sqrt()));
    }

    #[test]
    fn test_vis_viva_circular() {
        // For circular orbit (r = a), vis-viva gives circular velocity
        let r = 1837.4;
        let a = r;
        let v = vis_viva_velocity(r, a, MU_MOON);
        let v_circ = circular_velocity(r, MU_MOON);
        assert!(approx_eq(v, v_circ));
    }

    #[test]
    fn test_is_closed() {
        let ellipse = OrbitalElements {
            semi_major_axis: 2000.0,
            eccentricity: 0.5,
            inclination: 0.0,
            raan: 0.0,
            arg_periapsis: 0.0,
            true_anomaly: 0.0,
        };
        assert!(ellipse.is_closed());

        let hyperbola = OrbitalElements {
            semi_major_axis: -2000.0,  // Negative for hyperbola
            eccentricity: 1.5,
            inclination: 0.0,
            raan: 0.0,
            arg_periapsis: 0.0,
            true_anomaly: 0.0,
        };
        assert!(!hyperbola.is_closed());
    }

    #[test]
    fn test_impacts_surface() {
        let low_orbit = OrbitalElements {
            semi_major_axis: 1800.0,
            eccentricity: 0.1,
            inclination: 0.0,
            raan: 0.0,
            arg_periapsis: 0.0,
            true_anomaly: 0.0,
        };
        // Periapsis = 1800 * 0.9 = 1620 < Moon radius (1737.4)
        assert!(low_orbit.impacts_surface(1737.4));

        let safe_orbit = OrbitalElements {
            semi_major_axis: 2000.0,
            eccentricity: 0.1,
            inclination: 0.0,
            raan: 0.0,
            arg_periapsis: 0.0,
            true_anomaly: 0.0,
        };
        // Periapsis = 2000 * 0.9 = 1800 > Moon radius
        assert!(!safe_orbit.impacts_surface(1737.4));
    }
}
