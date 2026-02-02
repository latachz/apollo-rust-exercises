//! Integration tests for Apollo Rust Exercises.
//!
//! Note: Exercise 00 has intentional compilation errors for students to fix.
//! These tests work with the other exercises.
//!
//! Run with: cargo test
//! Run specific exercise: cargo test ex01

use apollo_rust_exercises::*;
use apollo_rust_exercises::exercises::*;

// Re-export for convenience in tests
use ex01_vectors::Vector3D;
use ex02_matrices::Matrix3x3;

mod exercise_tests {
    use super::*;

    #[test]
    fn test_vector_creation() {
        let v = Vector3D::new(1.0, 2.0, 3.0);
        assert_eq!(v.x, 1.0);
        assert_eq!(v.y, 2.0);
        assert_eq!(v.z, 3.0);
    }

    #[test]
    fn test_vector_zero() {
        let v = Vector3D::zero();
        assert_eq!(v.x, 0.0);
        assert_eq!(v.y, 0.0);
        assert_eq!(v.z, 0.0);
    }

    #[test]
    fn test_matrix_identity() {
        let m = Matrix3x3::identity();
        assert_eq!(m.get(0, 0), 1.0);
        assert_eq!(m.get(1, 1), 1.0);
        assert_eq!(m.get(2, 2), 1.0);
        assert_eq!(m.get(0, 1), 0.0);
    }

    #[test]
    fn test_helpers_constants() {
        use apollo_rust_exercises::helpers::*;

        // Verify constants are reasonable
        assert!(MU_MOON > 0.0);
        assert!(MOON_RADIUS > 0.0);
        assert!(LUNAR_GRAVITY > 0.0);
        assert!(TWO_PI > 6.0 && TWO_PI < 7.0);
    }
}

/// Integration test: verify the complete workflow
#[test]
fn test_integration_vector_to_matrix() {
    let _v = Vector3D::new(1.0, 0.0, 0.0);
    let m = Matrix3x3::rotation_z(std::f64::consts::PI / 2.0);

    // Verify rotation matrix was created correctly
    // cos(90°) ≈ 0, sin(90°) ≈ 1
    assert!((m.get(0, 0) - 0.0).abs() < 1e-10);
    assert!((m.get(0, 1) - (-1.0)).abs() < 1e-10);
    assert!((m.get(1, 0) - 1.0).abs() < 1e-10);
}
