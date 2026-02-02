//! Exercise 12: Lunar Landing Simulation (Capstone)
//!
//! This is the capstone exercise. You'll integrate all the concepts from
//! previous exercises to simulate a complete lunar descent.
//!
//! # Your Mission
//!
//! Build a simulation that:
//! 1. Starts from lunar orbit
//! 2. Executes powered descent
//! 3. Lands safely on the Moon
//!
//! # This exercise uses:
//! - Vectors and matrices (Exercises 01-02)
//! - Coordinate transforms (Exercise 03)
//! - Orbital elements (Exercise 04)
//! - State vectors (Exercise 06)
//! - Guidance equations (Exercise 09)

use super::ex01_vectors::Vector3D;
use super::ex04_orbital_elements::StateVector;
use super::ex09_guidance_equations::{GuidanceState, GuidanceCommand, compute_guidance_command};
use crate::helpers::{LUNAR_GRAVITY, MOON_RADIUS};

/// Simulation configuration parameters.
#[derive(Debug, Clone)]
pub struct SimulationConfig {
    /// Time step for integration (seconds)
    pub dt: f64,
    /// Maximum simulation time (seconds)
    pub max_time: f64,
    /// Initial altitude above lunar surface (km)
    pub initial_altitude: f64,
    /// Initial horizontal velocity (km/s)
    pub initial_velocity: f64,
    /// Landing site coordinates (latitude, longitude in radians)
    pub landing_site: (f64, f64),
    /// LM dry mass (kg)
    pub dry_mass: f64,
    /// Initial fuel mass (kg)
    pub fuel_mass: f64,
    /// Descent engine thrust (N)
    pub max_thrust: f64,
    /// Descent engine specific impulse (s)
    pub isp: f64,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        SimulationConfig {
            dt: 1.0,               // 1 second time step
            max_time: 600.0,       // 10 minutes max
            initial_altitude: 15.0, // 15 km (start of powered descent)
            initial_velocity: 1.7,  // ~1.7 km/s orbital velocity
            landing_site: (0.0, 0.0),
            dry_mass: 4700.0,      // LM descent stage dry mass
            fuel_mass: 8200.0,     // Descent propellant
            max_thrust: 45000.0,   // DPS max thrust
            isp: 311.0,            // DPS Isp
        }
    }
}

/// State of the lunar module at a point in time.
#[derive(Debug, Clone)]
pub struct LanderState {
    /// Current time in simulation (seconds)
    pub time: f64,
    /// Position in Moon-centered frame (km)
    pub position: Vector3D,
    /// Velocity in Moon-centered frame (km/s)
    pub velocity: Vector3D,
    /// Current mass including fuel (kg)
    pub mass: f64,
    /// Fuel remaining (kg)
    pub fuel: f64,
    /// Current throttle setting (0.0 to 1.0)
    pub throttle: f64,
    /// Whether engines are firing
    pub engines_on: bool,
}

impl LanderState {
    /// Calculate altitude above lunar surface.
    pub fn altitude(&self) -> f64 {
        self.position.magnitude() - MOON_RADIUS
    }

    /// Calculate downrange distance from landing site.
    pub fn downrange(&self, target: &Vector3D) -> f64 {
        // TODO: Implement downrange calculation
        // This is the ground distance to the landing site
        todo!("Implement downrange")
    }

    /// Calculate vertical velocity (negative = descending).
    pub fn vertical_velocity(&self) -> f64 {
        // TODO: Implement vertical velocity calculation
        // Project velocity onto radial direction
        todo!("Implement vertical_velocity")
    }

    /// Calculate horizontal velocity.
    pub fn horizontal_velocity(&self) -> f64 {
        // TODO: Implement horizontal velocity calculation
        // Velocity component perpendicular to radial
        todo!("Implement horizontal_velocity")
    }

    /// Check if the lander has crashed (too fast at surface).
    pub fn has_crashed(&self) -> bool {
        // TODO: Implement crash detection
        // Crashed if altitude <= 0 and velocity too high
        // Safe landing requires < 2 m/s vertical, < 1 m/s horizontal
        todo!("Implement has_crashed")
    }

    /// Check if the lander has landed safely.
    pub fn has_landed_safely(&self) -> bool {
        // TODO: Implement safe landing detection
        todo!("Implement has_landed_safely")
    }
}

/// Result of the landing simulation.
#[derive(Debug, Clone)]
pub enum LandingResult {
    /// Successfully landed
    Success {
        final_state: LanderState,
        fuel_remaining: f64,
        landing_velocity: f64,
    },
    /// Crashed (too fast at touchdown)
    Crash {
        final_state: LanderState,
        impact_velocity: f64,
    },
    /// Ran out of fuel
    FuelExhausted {
        final_state: LanderState,
        altitude_at_exhaustion: f64,
    },
    /// Simulation timed out
    Timeout {
        final_state: LanderState,
    },
}

/// The main simulation struct.
pub struct LandingSimulation {
    config: SimulationConfig,
    state: LanderState,
    target_position: Vector3D,
    trajectory: Vec<LanderState>,
}

impl LandingSimulation {
    /// Create a new simulation with the given configuration.
    pub fn new(config: SimulationConfig) -> Self {
        // TODO: Initialize the simulation
        //
        // 1. Compute initial position from altitude
        // 2. Compute initial velocity (orbital velocity direction)
        // 3. Compute target position from landing site
        // 4. Create initial LanderState

        todo!("Implement new")
    }

    /// Run the simulation to completion.
    pub fn run(&mut self) -> LandingResult {
        // TODO: Implement the main simulation loop
        //
        // Loop until landed, crashed, fuel exhausted, or timeout:
        // 1. Compute guidance command
        // 2. Apply thrust and update velocity
        // 3. Update position
        // 4. Update mass (fuel consumption)
        // 5. Record state in trajectory
        // 6. Check termination conditions

        todo!("Implement run")
    }

    /// Execute one simulation step.
    fn step(&mut self) -> bool {
        // TODO: Implement single time step
        //
        // Returns true if simulation should continue, false if done

        todo!("Implement step")
    }

    /// Compute thrust vector from guidance.
    fn compute_thrust(&self) -> Vector3D {
        // TODO: Implement thrust computation
        //
        // 1. Create GuidanceState from current LanderState
        // 2. Get guidance command
        // 3. Convert acceleration to thrust vector
        // 4. Apply throttle limits

        todo!("Implement compute_thrust")
    }

    /// Update state based on thrust.
    fn apply_thrust(&mut self, thrust: &Vector3D) {
        // TODO: Implement state update
        //
        // 1. Compute acceleration = thrust/mass - gravity
        // 2. Integrate velocity: v += a * dt
        // 3. Integrate position: r += v * dt
        // 4. Update fuel mass

        todo!("Implement apply_thrust")
    }

    /// Get the recorded trajectory.
    pub fn get_trajectory(&self) -> &[LanderState] {
        &self.trajectory
    }

    /// Get the current state.
    pub fn get_state(&self) -> &LanderState {
        &self.state
    }
}

/// Compute gravity vector at a position.
fn gravity(position: &Vector3D) -> Vector3D {
    let r = position.magnitude();
    let g_mag = LUNAR_GRAVITY / 1000.0 * (MOON_RADIUS / r).powi(2);  // km/s²
    position.normalize().scale(-g_mag)
}

/// Compute fuel consumption rate.
///
/// # Arguments
/// * `thrust` - Thrust magnitude (N)
/// * `isp` - Specific impulse (s)
///
/// # Returns
/// Mass flow rate (kg/s)
fn fuel_consumption(thrust: f64, isp: f64) -> f64 {
    thrust / (isp * 9.81)  // kg/s
}

/// Print a summary of the landing result.
pub fn print_landing_summary(result: &LandingResult) {
    match result {
        LandingResult::Success { final_state, fuel_remaining, landing_velocity } => {
            println!("=== LANDING SUCCESS ===");
            println!("Fuel remaining: {:.1} kg", fuel_remaining);
            println!("Landing velocity: {:.2} m/s", landing_velocity * 1000.0);
            println!("Time: {:.1} s", final_state.time);
        }
        LandingResult::Crash { final_state, impact_velocity } => {
            println!("=== CRASH ===");
            println!("Impact velocity: {:.1} m/s", impact_velocity * 1000.0);
            println!("Time: {:.1} s", final_state.time);
        }
        LandingResult::FuelExhausted { final_state, altitude_at_exhaustion } => {
            println!("=== FUEL EXHAUSTED ===");
            println!("Altitude: {:.2} km", altitude_at_exhaustion);
            println!("Time: {:.1} s", final_state.time);
        }
        LandingResult::Timeout { final_state } => {
            println!("=== TIMEOUT ===");
            println!("Final altitude: {:.2} km", final_state.altitude());
            println!("Time: {:.1} s", final_state.time);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = SimulationConfig::default();
        assert!(config.initial_altitude > 0.0);
        assert!(config.fuel_mass > 0.0);
    }

    #[test]
    fn test_altitude_calculation() {
        let state = LanderState {
            time: 0.0,
            position: Vector3D::new(MOON_RADIUS + 15.0, 0.0, 0.0),
            velocity: Vector3D::zero(),
            mass: 10000.0,
            fuel: 5000.0,
            throttle: 0.0,
            engines_on: false,
        };

        let alt = state.altitude();
        assert!((alt - 15.0).abs() < 0.01);
    }

    #[test]
    fn test_gravity_at_surface() {
        let pos = Vector3D::new(MOON_RADIUS, 0.0, 0.0);
        let g = gravity(&pos);

        // Should point toward center
        assert!(g.x < 0.0);
        assert!(g.y.abs() < 1e-10);

        // Magnitude should be approximately 1.62 m/s² = 0.00162 km/s²
        let g_mag = g.magnitude();
        assert!((g_mag - 0.00162).abs() < 0.0001);
    }

    #[test]
    fn test_fuel_consumption() {
        let thrust = 45000.0;  // N
        let isp = 311.0;       // s
        let mdot = fuel_consumption(thrust, isp);

        // Should be about 14.75 kg/s
        assert!((mdot - 14.75).abs() < 0.1);
    }

    #[test]
    fn test_vertical_velocity() {
        // Descending straight down
        let state = LanderState {
            time: 0.0,
            position: Vector3D::new(MOON_RADIUS + 10.0, 0.0, 0.0),
            velocity: Vector3D::new(-0.1, 0.0, 0.0),  // Toward center
            mass: 10000.0,
            fuel: 5000.0,
            throttle: 0.0,
            engines_on: false,
        };

        let vv = state.vertical_velocity();
        assert!(vv < 0.0);  // Descending
        assert!((vv + 0.1).abs() < 0.01);
    }

    #[test]
    fn test_safe_landing_conditions() {
        // At surface with very low velocity
        let state = LanderState {
            time: 100.0,
            position: Vector3D::new(MOON_RADIUS + 0.0001, 0.0, 0.0),
            velocity: Vector3D::new(-0.001, 0.0005, 0.0),  // ~1.1 m/s total
            mass: 5000.0,
            fuel: 100.0,
            throttle: 0.0,
            engines_on: false,
        };

        assert!(state.has_landed_safely());
        assert!(!state.has_crashed());
    }

    #[test]
    fn test_crash_detection() {
        // At surface with high velocity
        let state = LanderState {
            time: 100.0,
            position: Vector3D::new(MOON_RADIUS, 0.0, 0.0),
            velocity: Vector3D::new(-0.1, 0.0, 0.0),  // 100 m/s!
            mass: 5000.0,
            fuel: 0.0,
            throttle: 0.0,
            engines_on: false,
        };

        assert!(state.has_crashed());
        assert!(!state.has_landed_safely());
    }

    // Integration test - runs the full simulation
    #[test]
    #[ignore]  // Remove this when exercise is complete
    fn test_simulation_runs() {
        let config = SimulationConfig::default();
        let mut sim = LandingSimulation::new(config);
        let result = sim.run();

        match result {
            LandingResult::Success { .. } => println!("Landed successfully!"),
            LandingResult::Crash { .. } => println!("Crashed!"),
            LandingResult::FuelExhausted { .. } => println!("Ran out of fuel!"),
            LandingResult::Timeout { .. } => println!("Timed out!"),
        }

        // Just verify it completes without panic
    }
}
