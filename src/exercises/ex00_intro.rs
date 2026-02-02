//! Exercise 00: Mission Briefing
//!
//! Welcome to Apollo Rust Exercises! This warmup exercise introduces you to
//! the Rust compiler and basic syntax.
//!
//! # Your Mission
//!
//! Fix the compilation errors in the code below. Each error teaches a
//! fundamental Rust concept.
//!
//! # AGC Context
//!
//! The Apollo Guidance Computer (AGC) had to be extremely reliable. A single
//! bug could strand astronauts in space. The Rust compiler's strict checks
//! serve a similar purpose - catching errors before they become disasters.

// ============================================================================
// TODO: Fix the compilation errors below!
// Run `cargo build` to see the errors, then fix them one by one.
// ============================================================================

/// Calculate the distance traveled given velocity and time.
/// This is a fundamental calculation used throughout the AGC.
///
/// # Arguments
/// * `velocity` - Speed in meters per second
/// * `time` - Duration in seconds
///
/// # Returns
/// Distance in meters
pub fn calculate_distance(velocity: f64, time: f64) -> f64 {
    // ERROR 1: Something is wrong with this line...
    // Hint: Rust expressions vs statements - when do you need a semicolon?
    velocity * time;
}

/// The Apollo missions used different engines for different phases.
/// This function returns the thrust for a given engine type.
pub fn get_engine_thrust(engine: &str) -> f64 {
    // ERROR 2: This match is incomplete!
    // Hint: What happens if someone passes an engine name we don't recognize?
    // The Rust compiler requires all possibilities to be handled.
    match engine {
        "SPS" => 91000.0,    // Service Propulsion System: 91 kN
        "DPS" => 45000.0,    // Descent Propulsion System: 45 kN
        "APS" => 16000.0,    // Ascent Propulsion System: 16 kN
        // What about other engine names?
    }
}

/// Mission status - demonstrates Rust enums
#[derive(Debug, PartialEq)]
pub enum MissionPhase {
    Launch,
    TranslunarInjection,
    LunarOrbit,
    Descent,
    Surface,
    Ascent,
    Return,
}

/// Get the next mission phase
pub fn next_phase(current: MissionPhase) -> Option<MissionPhase> {
    // ERROR 3: One of these lines has the wrong type!
    // Hint: The function returns Option<MissionPhase>, not MissionPhase
    match current {
        MissionPhase::Launch => Some(MissionPhase::TranslunarInjection),
        MissionPhase::TranslunarInjection => Some(MissionPhase::LunarOrbit),
        MissionPhase::LunarOrbit => Some(MissionPhase::Descent),
        MissionPhase::Descent => Some(MissionPhase::Surface),
        MissionPhase::Surface => Some(MissionPhase::Ascent),
        MissionPhase::Ascent => MissionPhase::Return,  // Oops!
        MissionPhase::Return => None, // Mission complete!
    }
}

/// Calculate the delta-v (change in velocity) needed for a maneuver.
/// This demonstrates mutability in Rust.
pub fn calculate_delta_v(initial_velocity: f64, final_velocity: f64) -> f64 {
    // ERROR 4: There's a mutability problem here!
    // Hint: In Rust, variables are immutable by default
    let result = 0.0;
    result = final_velocity - initial_velocity;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_distance() {
        // Apollo 11 traveled at about 39,000 km/h (10,833 m/s) to the Moon
        let velocity = 10833.0; // m/s
        let time = 3600.0;      // 1 hour in seconds
        let distance = calculate_distance(velocity, time);
        assert!((distance - 39_000_000.0).abs() < 2000.0); // ~39,000 km
    }

    #[test]
    fn test_engine_thrust() {
        assert_eq!(get_engine_thrust("SPS"), 91000.0);
        assert_eq!(get_engine_thrust("DPS"), 45000.0);
        assert_eq!(get_engine_thrust("unknown"), 0.0);
    }

    #[test]
    fn test_mission_phases() {
        let phase = MissionPhase::Launch;
        assert_eq!(next_phase(phase), Some(MissionPhase::TranslunarInjection));

        let final_phase = MissionPhase::Return;
        assert_eq!(next_phase(final_phase), None);
    }

    #[test]
    fn test_delta_v() {
        // To enter lunar orbit, Apollo needed to slow down by about 900 m/s
        let dv = calculate_delta_v(2400.0, 1500.0);
        assert!((dv - (-900.0)).abs() < 1.0);
    }
}
