//! Exercise 10: Quaternions
//!
//! Quaternions are 4D numbers that elegantly represent 3D rotations.
//! They avoid gimbal lock and interpolate smoothly - critical for spacecraft attitude.
//!
//! # Your Mission
//!
//! Implement quaternion operations for rotation representation.
//!
//! # AGC Context
//!
//! While the AGC primarily used Euler angles and direction cosine matrices,
//! modern spacecraft use quaternions extensively.

use super::ex01_vectors::Vector3D;
use super::ex02_matrices::Matrix3x3;
use std::f64::consts::PI;
use std::ops::{Add, Mul, Neg};

/// A quaternion representing a rotation in 3D space.
///
/// Stored as q = w + xi + yj + zk where (x, y, z) is the vector part
/// and w is the scalar part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quaternion {
    /// Scalar (real) component
    pub w: f64,
    /// First imaginary component (i)
    pub x: f64,
    /// Second imaginary component (j)
    pub y: f64,
    /// Third imaginary component (k)
    pub z: f64,
}

impl Quaternion {
    /// Create a new quaternion from components.
    pub fn new(w: f64, x: f64, y: f64, z: f64) -> Self {
        Quaternion { w, x, y, z }
    }

    /// Create an identity quaternion (no rotation).
    pub fn identity() -> Self {
        Quaternion::new(1.0, 0.0, 0.0, 0.0)
    }

    /// Create a quaternion from an axis and angle.
    ///
    /// # Arguments
    /// * `axis` - The axis of rotation (will be normalized)
    /// * `angle` - The rotation angle in radians
    ///
    /// # Example
    /// ```
    /// use apollo_rust_exercises::exercises::ex10_quaternions::Quaternion;
    /// use apollo_rust_exercises::Vector3D;
    /// use std::f64::consts::PI;
    ///
    /// // 90 degree rotation around Z axis
    /// let q = Quaternion::from_axis_angle(&Vector3D::unit_z(), PI / 2.0);
    /// ```
    pub fn from_axis_angle(axis: &Vector3D, angle: f64) -> Self {
        // TODO: Implement axis-angle to quaternion conversion
        //
        // Formula:
        //   w = cos(angle/2)
        //   (x, y, z) = sin(angle/2) * axis_normalized

        todo!("Implement from_axis_angle")
    }

    /// Extract the axis and angle from this quaternion.
    ///
    /// Returns (axis, angle) where angle is in radians.
    /// For identity quaternion, returns (unit_z, 0).
    pub fn to_axis_angle(&self) -> (Vector3D, f64) {
        // TODO: Implement quaternion to axis-angle conversion
        //
        // angle = 2 * acos(w)
        // axis = (x, y, z) / sin(angle/2)
        //
        // Handle the case where angle ≈ 0

        todo!("Implement to_axis_angle")
    }

    /// Create a quaternion from Euler angles (ZYX order: yaw, pitch, roll).
    ///
    /// # Arguments
    /// * `roll` - Rotation around X axis (radians)
    /// * `pitch` - Rotation around Y axis (radians)
    /// * `yaw` - Rotation around Z axis (radians)
    pub fn from_euler(roll: f64, pitch: f64, yaw: f64) -> Self {
        // TODO: Implement Euler to quaternion conversion
        //
        // Compute individual axis quaternions and multiply

        todo!("Implement from_euler")
    }

    /// Extract Euler angles (ZYX order) from this quaternion.
    ///
    /// Returns (roll, pitch, yaw) in radians.
    /// Note: This can have gimbal lock issues near pitch = ±90°
    pub fn to_euler(&self) -> (f64, f64, f64) {
        // TODO: Implement quaternion to Euler conversion
        //
        // roll = atan2(2(wy + xz), 1 - 2(y² + z²))
        // pitch = asin(2(wx - yz))
        // yaw = atan2(2(wz + xy), 1 - 2(y² + z²))

        todo!("Implement to_euler")
    }

    /// Compute the magnitude (norm) of the quaternion.
    pub fn magnitude(&self) -> f64 {
        // TODO: Implement magnitude
        todo!("Implement magnitude")
    }

    /// Normalize this quaternion to unit length.
    ///
    /// Rotation quaternions should always be unit quaternions.
    pub fn normalize(&self) -> Self {
        // TODO: Implement normalization
        todo!("Implement normalize")
    }

    /// Compute the conjugate of this quaternion.
    ///
    /// For unit quaternions, conjugate equals inverse.
    pub fn conjugate(&self) -> Self {
        // TODO: Implement conjugate
        // Conjugate: (w, -x, -y, -z)
        todo!("Implement conjugate")
    }

    /// Compute the inverse of this quaternion.
    ///
    /// For unit quaternions, inverse equals conjugate.
    pub fn inverse(&self) -> Self {
        // TODO: Implement inverse
        // Inverse = conjugate / magnitude²
        todo!("Implement inverse")
    }

    /// Multiply two quaternions (compose rotations).
    ///
    /// Note: Quaternion multiplication is NOT commutative!
    /// q1 * q2 applies q2 first, then q1.
    pub fn multiply(&self, other: &Quaternion) -> Self {
        // TODO: Implement quaternion multiplication
        //
        // Hamilton product:
        // w = w1*w2 - x1*x2 - y1*y2 - z1*z2
        // x = w1*x2 + x1*w2 + y1*z2 - z1*y2
        // y = w1*y2 - x1*z2 + y1*w2 + z1*x2
        // z = w1*z2 + x1*y2 - y1*x2 + z1*w2

        todo!("Implement multiply")
    }

    /// Rotate a vector by this quaternion.
    ///
    /// # Example
    /// ```
    /// use apollo_rust_exercises::exercises::ex10_quaternions::Quaternion;
    /// use apollo_rust_exercises::Vector3D;
    /// use std::f64::consts::PI;
    ///
    /// // Rotate unit_x by 90° around Z -> should give unit_y
    /// let q = Quaternion::from_axis_angle(&Vector3D::unit_z(), PI / 2.0);
    /// let rotated = q.rotate_vector(&Vector3D::unit_x());
    /// ```
    pub fn rotate_vector(&self, v: &Vector3D) -> Vector3D {
        // TODO: Implement vector rotation
        //
        // v' = q * v * q⁻¹
        // where v is treated as quaternion (0, vx, vy, vz)

        todo!("Implement rotate_vector")
    }

    /// Convert this quaternion to a rotation matrix.
    pub fn to_matrix(&self) -> Matrix3x3 {
        // TODO: Implement quaternion to matrix conversion
        //
        // See standard formula for quaternion -> DCM

        todo!("Implement to_matrix")
    }

    /// Create a quaternion from a rotation matrix.
    pub fn from_matrix(m: &Matrix3x3) -> Self {
        // TODO: Implement matrix to quaternion conversion
        // Uses Shepperd's method for numerical stability

        todo!("Implement from_matrix")
    }

    /// Spherical linear interpolation between two quaternions.
    ///
    /// # Arguments
    /// * `other` - Target quaternion
    /// * `t` - Interpolation parameter (0 = self, 1 = other)
    ///
    /// # Returns
    /// Smoothly interpolated quaternion
    pub fn slerp(&self, other: &Quaternion, t: f64) -> Self {
        // TODO: Implement SLERP
        //
        // 1. Compute dot product (cosine of angle)
        // 2. If negative, negate one quaternion (shorter path)
        // 3. If nearly parallel, use linear interpolation
        // 4. Otherwise: slerp formula with sin

        todo!("Implement slerp")
    }

    /// Compute the dot product of two quaternions.
    pub fn dot(&self, other: &Quaternion) -> f64 {
        // TODO: Implement dot product
        todo!("Implement dot")
    }

    /// Check if this quaternion is approximately equal to another.
    pub fn approx_eq(&self, other: &Quaternion, epsilon: f64) -> bool {
        (self.w - other.w).abs() < epsilon
            && (self.x - other.x).abs() < epsilon
            && (self.y - other.y).abs() < epsilon
            && (self.z - other.z).abs() < epsilon
    }
}

// Implement operators for cleaner syntax
impl Mul for Quaternion {
    type Output = Quaternion;

    fn mul(self, other: Quaternion) -> Quaternion {
        self.multiply(&other)
    }
}

impl Neg for Quaternion {
    type Output = Quaternion;

    fn neg(self) -> Quaternion {
        Quaternion::new(-self.w, -self.x, -self.y, -self.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f64 = 1e-10;

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < EPSILON
    }

    #[test]
    fn test_identity() {
        let q = Quaternion::identity();
        assert!(approx_eq(q.w, 1.0));
        assert!(approx_eq(q.x, 0.0));
        assert!(approx_eq(q.y, 0.0));
        assert!(approx_eq(q.z, 0.0));
    }

    #[test]
    fn test_magnitude() {
        let q = Quaternion::identity();
        assert!(approx_eq(q.magnitude(), 1.0));

        let q2 = Quaternion::new(1.0, 1.0, 1.0, 1.0);
        assert!(approx_eq(q2.magnitude(), 2.0));
    }

    #[test]
    fn test_normalize() {
        let q = Quaternion::new(1.0, 1.0, 1.0, 1.0);
        let n = q.normalize();
        assert!(approx_eq(n.magnitude(), 1.0));
    }

    #[test]
    fn test_conjugate() {
        let q = Quaternion::new(1.0, 2.0, 3.0, 4.0);
        let c = q.conjugate();
        assert!(approx_eq(c.w, 1.0));
        assert!(approx_eq(c.x, -2.0));
        assert!(approx_eq(c.y, -3.0));
        assert!(approx_eq(c.z, -4.0));
    }

    #[test]
    fn test_multiply_identity() {
        let q = Quaternion::from_axis_angle(&Vector3D::unit_z(), PI / 4.0);
        let identity = Quaternion::identity();

        let result = q * identity;
        assert!(q.approx_eq(&result, EPSILON));
    }

    #[test]
    fn test_inverse() {
        let q = Quaternion::from_axis_angle(&Vector3D::unit_z(), PI / 4.0);
        let inv = q.inverse();
        let product = q * inv;

        assert!(product.approx_eq(&Quaternion::identity(), EPSILON));
    }

    #[test]
    fn test_axis_angle_roundtrip() {
        let axis = Vector3D::new(1.0, 1.0, 1.0).normalize();
        let angle = 0.5;

        let q = Quaternion::from_axis_angle(&axis, angle);
        let (axis_back, angle_back) = q.to_axis_angle();

        assert!(approx_eq(angle, angle_back));
        assert!(approx_eq(axis.x, axis_back.x));
        assert!(approx_eq(axis.y, axis_back.y));
        assert!(approx_eq(axis.z, axis_back.z));
    }

    #[test]
    fn test_rotate_vector_90_z() {
        // Rotate unit_x by 90° around Z -> should give unit_y
        let q = Quaternion::from_axis_angle(&Vector3D::unit_z(), PI / 2.0);
        let rotated = q.rotate_vector(&Vector3D::unit_x());

        assert!(approx_eq(rotated.x, 0.0));
        assert!(approx_eq(rotated.y, 1.0));
        assert!(approx_eq(rotated.z, 0.0));
    }

    #[test]
    fn test_rotate_vector_180() {
        // Rotate unit_x by 180° around Z -> should give -unit_x
        let q = Quaternion::from_axis_angle(&Vector3D::unit_z(), PI);
        let rotated = q.rotate_vector(&Vector3D::unit_x());

        assert!(approx_eq(rotated.x, -1.0));
        assert!(approx_eq(rotated.y, 0.0));
        assert!(approx_eq(rotated.z, 0.0));
    }

    #[test]
    fn test_slerp_endpoints() {
        let q1 = Quaternion::identity();
        let q2 = Quaternion::from_axis_angle(&Vector3D::unit_z(), PI / 2.0);

        let s0 = q1.slerp(&q2, 0.0);
        let s1 = q1.slerp(&q2, 1.0);

        assert!(s0.approx_eq(&q1, EPSILON));
        assert!(s1.approx_eq(&q2, EPSILON));
    }

    #[test]
    fn test_slerp_midpoint() {
        let q1 = Quaternion::identity();
        let q2 = Quaternion::from_axis_angle(&Vector3D::unit_z(), PI / 2.0);

        let mid = q1.slerp(&q2, 0.5);

        // Midpoint should be 45° rotation
        let expected = Quaternion::from_axis_angle(&Vector3D::unit_z(), PI / 4.0);
        assert!(mid.approx_eq(&expected, EPSILON));
    }

    #[test]
    fn test_matrix_roundtrip() {
        let q = Quaternion::from_axis_angle(
            &Vector3D::new(1.0, 2.0, 3.0).normalize(),
            0.7,
        );

        let m = q.to_matrix();
        let q_back = Quaternion::from_matrix(&m);

        // Quaternions q and -q represent the same rotation
        assert!(
            q.approx_eq(&q_back, EPSILON) || q.approx_eq(&(-q_back), EPSILON)
        );
    }
}
