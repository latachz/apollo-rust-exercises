//! Exercise 01: Vector Operations
//!
//! Vectors are the foundation of all AGC calculations. Position, velocity,
//! and acceleration are all represented as 3D vectors.
//!
//! # Your Mission
//!
//! Implement a `Vector3D` struct with essential operations: addition,
//! subtraction, dot product, cross product, magnitude, and normalization.
//!
//! # AGC Context
//!
//! The AGC stored vectors in "double precision" (two 15-bit words per component).
//! Operations like VXSC (vector times scalar) and VXV (cross product) were
//! implemented as interpretive instructions.
//!
//! From SINGLE_PRECISION_SUBROUTINES.agc:
//! ```agc
//! # VECTOR CROSS PRODUCT
//! # COMPUTES VXV = V1 X V2
//!         EXTEND
//!         DCA     V1Y
//!         EXTEND
//!         DCS     V2Z
//!         ...
//! ```

use std::ops::{Add, Sub, Mul, Neg};

/// A 3D vector representing position, velocity, or other physical quantities.
///
/// In the AGC, vectors were stored as three double-precision values (6 words total).
/// We use f64 for each component for modern precision.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector3D {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vector3D {
    /// Create a new vector with the given components.
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Vector3D { x, y, z }
    }

    /// Create a zero vector (origin).
    pub fn zero() -> Self {
        Vector3D::new(0.0, 0.0, 0.0)
    }

    /// Create a unit vector along the X axis.
    pub fn unit_x() -> Self {
        Vector3D::new(1.0, 0.0, 0.0)
    }

    /// Create a unit vector along the Y axis.
    pub fn unit_y() -> Self {
        Vector3D::new(0.0, 1.0, 0.0)
    }

    /// Create a unit vector along the Z axis.
    pub fn unit_z() -> Self {
        Vector3D::new(0.0, 0.0, 1.0)
    }

    /// Compute the dot product of this vector with another.
    ///
    /// The dot product gives the "projection" of one vector onto another,
    /// and equals |a| * |b| * cos(angle).
    ///
    /// # AGC Usage
    /// Used in orbital mechanics to compute angles between vectors
    /// and in the guidance equations.
    ///
    /// # Example
    /// ```
    /// use apollo_rust_exercises::Vector3D;
    /// let a = Vector3D::new(1.0, 2.0, 3.0);
    /// let b = Vector3D::new(4.0, 5.0, 6.0);
    /// assert_eq!(a.dot(&b), 32.0); // 1*4 + 2*5 + 3*6
    /// ```
    pub fn dot(&self, other: &Vector3D) -> f64 {
        // TODO: Implement the dot product
        // Formula: a·b = ax*bx + ay*by + az*bz
        todo!("Implement dot product")
    }

    /// Compute the cross product of this vector with another.
    ///
    /// The cross product produces a vector perpendicular to both inputs,
    /// with magnitude |a| * |b| * sin(angle).
    ///
    /// # AGC Usage
    /// Critical for computing orbital angular momentum, thrust direction,
    /// and attitude maneuvers.
    ///
    /// # Example
    /// ```
    /// use apollo_rust_exercises::Vector3D;
    /// let x = Vector3D::unit_x();
    /// let y = Vector3D::unit_y();
    /// let z = x.cross(&y);
    /// assert_eq!(z, Vector3D::unit_z());
    /// ```
    pub fn cross(&self, other: &Vector3D) -> Vector3D {
        // TODO: Implement the cross product
        // Formula: a×b = (ay*bz - az*by, az*bx - ax*bz, ax*by - ay*bx)
        todo!("Implement cross product")
    }

    /// Compute the magnitude (length) of this vector.
    ///
    /// # AGC Usage
    /// The ABVAL routine computed vector magnitude for distance calculations.
    ///
    /// # Example
    /// ```
    /// use apollo_rust_exercises::Vector3D;
    /// let v = Vector3D::new(3.0, 4.0, 0.0);
    /// assert_eq!(v.magnitude(), 5.0);
    /// ```
    pub fn magnitude(&self) -> f64 {
        // TODO: Implement magnitude calculation
        // Formula: |v| = sqrt(x² + y² + z²)
        todo!("Implement magnitude")
    }

    /// Compute the squared magnitude (avoids sqrt for performance).
    ///
    /// Useful when comparing distances - if |a| > |b|, then |a|² > |b|².
    pub fn magnitude_squared(&self) -> f64 {
        // TODO: Implement squared magnitude
        todo!("Implement magnitude_squared")
    }

    /// Normalize this vector to unit length.
    ///
    /// Returns a vector pointing in the same direction with magnitude 1.
    /// Returns zero vector if the input has zero magnitude.
    ///
    /// # AGC Usage
    /// The UNIT routine normalized vectors for direction calculations.
    ///
    /// # Example
    /// ```
    /// use apollo_rust_exercises::Vector3D;
    /// let v = Vector3D::new(3.0, 0.0, 4.0);
    /// let n = v.normalize();
    /// assert!((n.magnitude() - 1.0).abs() < 1e-10);
    /// ```
    pub fn normalize(&self) -> Vector3D {
        // TODO: Implement normalization
        // Return self / |self|, or zero if magnitude is zero
        todo!("Implement normalize")
    }

    /// Scale this vector by a scalar value.
    ///
    /// # AGC Usage
    /// The VXSC (Vector times Scalar) instruction.
    pub fn scale(&self, scalar: f64) -> Vector3D {
        // TODO: Implement scalar multiplication
        todo!("Implement scale")
    }

    /// Compute the angle between this vector and another (in radians).
    ///
    /// # AGC Usage
    /// Used in attitude calculations and orbital plane changes.
    pub fn angle_to(&self, other: &Vector3D) -> f64 {
        // TODO: Implement angle calculation
        // Formula: angle = acos(a·b / (|a| * |b|))
        todo!("Implement angle_to")
    }
}

// Implement operator overloading for cleaner syntax

impl Add for Vector3D {
    type Output = Vector3D;

    fn add(self, other: Vector3D) -> Vector3D {
        // TODO: Implement vector addition
        todo!("Implement Add trait")
    }
}

impl Sub for Vector3D {
    type Output = Vector3D;

    fn sub(self, other: Vector3D) -> Vector3D {
        // TODO: Implement vector subtraction
        todo!("Implement Sub trait")
    }
}

impl Neg for Vector3D {
    type Output = Vector3D;

    fn neg(self) -> Vector3D {
        // TODO: Implement vector negation
        todo!("Implement Neg trait")
    }
}

impl Mul<f64> for Vector3D {
    type Output = Vector3D;

    fn mul(self, scalar: f64) -> Vector3D {
        self.scale(scalar)
    }
}

impl Mul<Vector3D> for f64 {
    type Output = Vector3D;

    fn mul(self, vector: Vector3D) -> Vector3D {
        vector.scale(self)
    }
}

// Solution implementations (compiled only with --features solutions)
#[cfg(feature = "solutions")]
mod solutions {
    use super::*;

    impl Vector3D {
        pub fn dot_solution(&self, other: &Vector3D) -> f64 {
            self.x * other.x + self.y * other.y + self.z * other.z
        }

        pub fn cross_solution(&self, other: &Vector3D) -> Vector3D {
            Vector3D::new(
                self.y * other.z - self.z * other.y,
                self.z * other.x - self.x * other.z,
                self.x * other.y - self.y * other.x,
            )
        }

        pub fn magnitude_solution(&self) -> f64 {
            (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
        }

        pub fn magnitude_squared_solution(&self) -> f64 {
            self.x * self.x + self.y * self.y + self.z * self.z
        }

        pub fn normalize_solution(&self) -> Vector3D {
            let mag = self.magnitude_solution();
            if mag < 1e-12 {
                Vector3D::zero()
            } else {
                Vector3D::new(self.x / mag, self.y / mag, self.z / mag)
            }
        }

        pub fn scale_solution(&self, scalar: f64) -> Vector3D {
            Vector3D::new(self.x * scalar, self.y * scalar, self.z * scalar)
        }

        pub fn angle_to_solution(&self, other: &Vector3D) -> f64 {
            let dot = self.dot_solution(other);
            let mags = self.magnitude_solution() * other.magnitude_solution();
            if mags < 1e-12 {
                0.0
            } else {
                (dot / mags).clamp(-1.0, 1.0).acos()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    const EPSILON: f64 = 1e-10;

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < EPSILON
    }

    #[test]
    fn test_vector_creation() {
        let v = Vector3D::new(1.0, 2.0, 3.0);
        assert_eq!(v.x, 1.0);
        assert_eq!(v.y, 2.0);
        assert_eq!(v.z, 3.0);
    }

    #[test]
    fn test_zero_vector() {
        let z = Vector3D::zero();
        assert_eq!(z.x, 0.0);
        assert_eq!(z.y, 0.0);
        assert_eq!(z.z, 0.0);
    }

    #[test]
    fn test_dot_product() {
        let a = Vector3D::new(1.0, 2.0, 3.0);
        let b = Vector3D::new(4.0, 5.0, 6.0);
        assert!(approx_eq(a.dot(&b), 32.0));
    }

    #[test]
    fn test_dot_product_perpendicular() {
        let x = Vector3D::unit_x();
        let y = Vector3D::unit_y();
        assert!(approx_eq(x.dot(&y), 0.0));
    }

    #[test]
    fn test_cross_product() {
        let x = Vector3D::unit_x();
        let y = Vector3D::unit_y();
        let z = x.cross(&y);
        assert!(approx_eq(z.x, 0.0));
        assert!(approx_eq(z.y, 0.0));
        assert!(approx_eq(z.z, 1.0));
    }

    #[test]
    fn test_cross_product_anticommutative() {
        let a = Vector3D::new(1.0, 2.0, 3.0);
        let b = Vector3D::new(4.0, 5.0, 6.0);
        let ab = a.cross(&b);
        let ba = b.cross(&a);
        assert!(approx_eq(ab.x, -ba.x));
        assert!(approx_eq(ab.y, -ba.y));
        assert!(approx_eq(ab.z, -ba.z));
    }

    #[test]
    fn test_magnitude() {
        let v = Vector3D::new(3.0, 4.0, 0.0);
        assert!(approx_eq(v.magnitude(), 5.0));
    }

    #[test]
    fn test_magnitude_3d() {
        let v = Vector3D::new(1.0, 2.0, 2.0);
        assert!(approx_eq(v.magnitude(), 3.0));
    }

    #[test]
    fn test_normalize() {
        let v = Vector3D::new(3.0, 0.0, 4.0);
        let n = v.normalize();
        assert!(approx_eq(n.magnitude(), 1.0));
        assert!(approx_eq(n.x, 0.6));
        assert!(approx_eq(n.y, 0.0));
        assert!(approx_eq(n.z, 0.8));
    }

    #[test]
    fn test_normalize_zero() {
        let z = Vector3D::zero();
        let n = z.normalize();
        assert!(approx_eq(n.magnitude(), 0.0));
    }

    #[test]
    fn test_scale() {
        let v = Vector3D::new(1.0, 2.0, 3.0);
        let scaled = v.scale(2.0);
        assert!(approx_eq(scaled.x, 2.0));
        assert!(approx_eq(scaled.y, 4.0));
        assert!(approx_eq(scaled.z, 6.0));
    }

    #[test]
    fn test_angle_to() {
        let x = Vector3D::unit_x();
        let y = Vector3D::unit_y();
        assert!(approx_eq(x.angle_to(&y), PI / 2.0));
    }

    #[test]
    fn test_angle_to_same() {
        let v = Vector3D::new(1.0, 1.0, 1.0);
        assert!(approx_eq(v.angle_to(&v), 0.0));
    }

    #[test]
    fn test_angle_to_opposite() {
        let v = Vector3D::new(1.0, 0.0, 0.0);
        let neg_v = Vector3D::new(-1.0, 0.0, 0.0);
        assert!(approx_eq(v.angle_to(&neg_v), PI));
    }

    #[test]
    fn test_add() {
        let a = Vector3D::new(1.0, 2.0, 3.0);
        let b = Vector3D::new(4.0, 5.0, 6.0);
        let c = a + b;
        assert!(approx_eq(c.x, 5.0));
        assert!(approx_eq(c.y, 7.0));
        assert!(approx_eq(c.z, 9.0));
    }

    #[test]
    fn test_sub() {
        let a = Vector3D::new(4.0, 5.0, 6.0);
        let b = Vector3D::new(1.0, 2.0, 3.0);
        let c = a - b;
        assert!(approx_eq(c.x, 3.0));
        assert!(approx_eq(c.y, 3.0));
        assert!(approx_eq(c.z, 3.0));
    }

    #[test]
    fn test_neg() {
        let v = Vector3D::new(1.0, -2.0, 3.0);
        let neg = -v;
        assert!(approx_eq(neg.x, -1.0));
        assert!(approx_eq(neg.y, 2.0));
        assert!(approx_eq(neg.z, -3.0));
    }

    #[test]
    fn test_mul_scalar() {
        let v = Vector3D::new(1.0, 2.0, 3.0);
        let scaled = v * 3.0;
        assert!(approx_eq(scaled.x, 3.0));
        assert!(approx_eq(scaled.y, 6.0));
        assert!(approx_eq(scaled.z, 9.0));
    }

    #[test]
    fn test_scalar_mul() {
        let v = Vector3D::new(1.0, 2.0, 3.0);
        let scaled = 3.0 * v;
        assert!(approx_eq(scaled.x, 3.0));
        assert!(approx_eq(scaled.y, 6.0));
        assert!(approx_eq(scaled.z, 9.0));
    }
}
