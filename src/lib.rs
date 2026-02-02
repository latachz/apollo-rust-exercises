//! # Apollo Rust Exercises
//!
//! Learn Rust by implementing Apollo 11 guidance computer algorithms.
//!
//! This crate contains exercises and solutions for learning Rust through
//! the lens of space navigation algorithms used in the Apollo program.

pub mod helpers;

// Exercise modules - each contains exercise.rs and optionally solution.rs
pub mod exercises {
    pub mod ex00_intro;
    pub mod ex01_vectors;
    pub mod ex02_matrices;
    pub mod ex03_coordinates;
    pub mod ex04_orbital_elements;
    pub mod ex05_keplers_equation;
    pub mod ex06_state_vectors;
    pub mod ex07_conic_trajectories;
    pub mod ex08_lambert_problem;
    pub mod ex09_guidance_equations;
    pub mod ex10_quaternions;
    pub mod ex11_gimbal_lock;
    pub mod ex12_landing_simulation;
}

// Re-export commonly used types for convenience
pub use exercises::ex01_vectors::Vector3D;
pub use exercises::ex02_matrices::Matrix3x3;
