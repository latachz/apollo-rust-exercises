//! Exercise 06: State Vectors
//!
//! A state vector completely describes the motion of a spacecraft: position and velocity.
//! Propagating state vectors forward in time is the core of orbital prediction.
//!
//! # Your Mission
//!
//! Implement state vector propagation using the solutions from previous exercises.
//!
//! # AGC Context
//!
//! The AGC maintained the current state vector and continuously updated it.
//! Every guidance decision depended on knowing exactly where the spacecraft
//! was and where it was going.

use super::ex01_vectors::Vector3D;
use super::ex04_orbital_elements::{OrbitalElements, StateVector};
use super::ex05_keplers_equation::{solve_kepler, eccentric_to_true_anomaly, true_to_mean_anomaly};
use crate::helpers::{MU_MOON, TWO_PI};
use std::f64::consts::PI;

/// Propagate a state vector forward in time using Keplerian motion.
///
/// This assumes two-body motion (no perturbations).
///
/// # Arguments
/// * `initial` - Starting state vector
/// * `delta_t` - Time to propagate forward (seconds)
/// * `mu` - Gravitational parameter (km³/s²)
///
/// # Returns
/// The state vector at the new time
///
/// # AGC Context
/// This is essentially what the AGC's "coasting integration" did between
/// burns - predict where the spacecraft would be.
pub fn propagate_kepler(initial: &StateVector, delta_t: f64, mu: f64) -> StateVector {
    // TODO: Implement Keplerian propagation
    //
    // Steps:
    // 1. Convert initial state to orbital elements
    // 2. Compute mean motion: n = sqrt(mu/a³)
    // 3. Compute initial mean anomaly from initial true anomaly
    // 4. Propagate mean anomaly: M_new = M_old + n*delta_t
    // 5. Solve Kepler's equation to get new eccentric anomaly
    // 6. Convert to new true anomaly
    // 7. Convert back to state vector with new true anomaly

    todo!("Implement propagate_kepler")
}

/// Time derivative of a state vector (for numerical integration).
///
/// This gives the "rate of change" of the state vector due to gravity.
///
/// # Returns
/// A StateVector where:
/// - position = velocity (rate of change of position)
/// - velocity = acceleration (gravitational)
pub fn state_derivative(state: &StateVector, mu: f64) -> StateVector {
    // TODO: Implement state derivative
    //
    // dr/dt = v (velocity is the derivative of position)
    // dv/dt = -mu/r³ * r (gravitational acceleration)

    todo!("Implement state_derivative")
}

/// Propagate state using simple Euler integration (for comparison/learning).
///
/// Note: This is NOT accurate for orbital mechanics but demonstrates the concept.
///
/// # Arguments
/// * `initial` - Starting state
/// * `delta_t` - Total time to propagate
/// * `dt` - Time step for integration
/// * `mu` - Gravitational parameter
pub fn propagate_euler(initial: &StateVector, delta_t: f64, dt: f64, mu: f64) -> StateVector {
    // TODO: Implement Euler integration
    //
    // Loop:
    //   derivative = state_derivative(current_state, mu)
    //   position += velocity * dt
    //   velocity += acceleration * dt

    todo!("Implement propagate_euler")
}

/// Propagate state using 4th-order Runge-Kutta integration.
///
/// Much more accurate than Euler for orbital mechanics.
pub fn propagate_rk4(initial: &StateVector, delta_t: f64, dt: f64, mu: f64) -> StateVector {
    // TODO: Implement RK4 integration
    //
    // For each step:
    //   k1 = dt * f(t, y)
    //   k2 = dt * f(t + dt/2, y + k1/2)
    //   k3 = dt * f(t + dt/2, y + k2/2)
    //   k4 = dt * f(t + dt, y + k3)
    //   y_new = y + (k1 + 2*k2 + 2*k3 + k4) / 6

    todo!("Implement propagate_rk4")
}

/// Calculate the orbital period from a state vector.
pub fn period_from_state(state: &StateVector, mu: f64) -> f64 {
    // TODO: Compute period from state vector
    // Use vis-viva to get semi-major axis, then T = 2π * sqrt(a³/μ)

    todo!("Implement period_from_state")
}

/// Calculate specific orbital energy from state.
pub fn energy_from_state(state: &StateVector, mu: f64) -> f64 {
    // TODO: Compute specific energy
    // ε = v²/2 - μ/r

    todo!("Implement energy_from_state")
}

/// Calculate specific angular momentum vector from state.
pub fn angular_momentum(state: &StateVector) -> Vector3D {
    // TODO: Compute angular momentum
    // h = r × v

    todo!("Implement angular_momentum")
}

/// Check if two state vectors are approximately equal.
pub fn states_approx_equal(s1: &StateVector, s2: &StateVector, pos_tol: f64, vel_tol: f64) -> bool {
    let pos_diff = (s1.position.x - s2.position.x).powi(2)
        + (s1.position.y - s2.position.y).powi(2)
        + (s1.position.z - s2.position.z).powi(2);

    let vel_diff = (s1.velocity.x - s2.velocity.x).powi(2)
        + (s1.velocity.y - s2.velocity.y).powi(2)
        + (s1.velocity.z - s2.velocity.z).powi(2);

    pos_diff.sqrt() < pos_tol && vel_diff.sqrt() < vel_tol
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helpers::MOON_RADIUS;

    const EPSILON: f64 = 1e-6;

    fn circular_orbit_state(radius: f64, mu: f64) -> StateVector {
        // Circular orbit in XY plane
        let v = (mu / radius).sqrt();
        StateVector::new(
            Vector3D::new(radius, 0.0, 0.0),
            Vector3D::new(0.0, v, 0.0),
        )
    }

    #[test]
    fn test_state_derivative() {
        let state = circular_orbit_state(MOON_RADIUS + 100.0, MU_MOON);
        let deriv = state_derivative(&state, MU_MOON);

        // Derivative of position should be velocity
        assert!((deriv.position.x - state.velocity.x).abs() < EPSILON);
        assert!((deriv.position.y - state.velocity.y).abs() < EPSILON);

        // Acceleration should point toward center (negative x)
        assert!(deriv.velocity.x < 0.0);
    }

    #[test]
    fn test_angular_momentum() {
        let state = circular_orbit_state(MOON_RADIUS + 100.0, MU_MOON);
        let h = angular_momentum(&state);

        // For orbit in XY plane, h should point in +Z direction
        assert!(h.z > 0.0);
        assert!(h.x.abs() < EPSILON);
        assert!(h.y.abs() < EPSILON);
    }

    #[test]
    fn test_energy_circular() {
        let r = MOON_RADIUS + 100.0;
        let state = circular_orbit_state(r, MU_MOON);
        let energy = energy_from_state(&state, MU_MOON);

        // For circular orbit: ε = -μ/(2r)
        let expected = -MU_MOON / (2.0 * r);
        assert!((energy - expected).abs() < 1e-3);
    }

    #[test]
    fn test_period_circular() {
        let r = MOON_RADIUS + 100.0;
        let state = circular_orbit_state(r, MU_MOON);
        let period = period_from_state(&state, MU_MOON);

        // T = 2π * sqrt(r³/μ) for circular
        let expected = TWO_PI * (r.powi(3) / MU_MOON).sqrt();
        assert!((period - expected).abs() < 1.0);  // Within 1 second
    }

    #[test]
    fn test_propagate_full_orbit() {
        let r = MOON_RADIUS + 100.0;
        let state = circular_orbit_state(r, MU_MOON);
        let period = period_from_state(&state, MU_MOON);

        // After one full period, should return to same state
        let final_state = propagate_kepler(&state, period, MU_MOON);

        assert!(states_approx_equal(&state, &final_state, 1.0, 0.001));
    }

    #[test]
    fn test_propagate_half_orbit() {
        let r = MOON_RADIUS + 100.0;
        let state = circular_orbit_state(r, MU_MOON);
        let period = period_from_state(&state, MU_MOON);

        // After half period, should be on opposite side
        let final_state = propagate_kepler(&state, period / 2.0, MU_MOON);

        // Position should be approximately (-r, 0, 0)
        assert!((final_state.position.x + r).abs() < 1.0);
        assert!(final_state.position.y.abs() < 1.0);
    }
}
