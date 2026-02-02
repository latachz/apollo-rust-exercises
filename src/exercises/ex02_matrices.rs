//! Exercise 02: Matrix Mathematics
//!
//! Matrices transform vectors between coordinate systems - essential for
//! converting between spacecraft body frame and inertial space.
//!
//! # Your Mission
//!
//! Implement a `Matrix3x3` struct for 3D transformations.
//!
//! # AGC Context
//!
//! The AGC used matrices extensively for coordinate transformations:
//! - Inertial to body frame
//! - Earth-centered to Moon-centered
//! - Platform alignment
//!
//! Matrix-vector multiplication was the MXV instruction.

use super::ex01_vectors::Vector3D;

/// A 3x3 matrix for coordinate transformations and rotations.
///
/// Stored in row-major order: data[row][col]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix3x3 {
    /// Matrix elements in row-major order
    pub data: [[f64; 3]; 3],
}

impl Matrix3x3 {
    /// Create a matrix from a 2D array (row-major).
    pub fn new(data: [[f64; 3]; 3]) -> Self {
        Matrix3x3 { data }
    }

    /// Create an identity matrix.
    ///
    /// The identity matrix leaves vectors unchanged when multiplied.
    pub fn identity() -> Self {
        Matrix3x3::new([
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ])
    }

    /// Create a zero matrix.
    pub fn zero() -> Self {
        Matrix3x3::new([
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
        ])
    }

    /// Create a rotation matrix around the X axis.
    ///
    /// # Arguments
    /// * `angle` - Rotation angle in radians
    pub fn rotation_x(angle: f64) -> Self {
        let c = angle.cos();
        let s = angle.sin();
        Matrix3x3::new([
            [1.0, 0.0, 0.0],
            [0.0, c, -s],
            [0.0, s, c],
        ])
    }

    /// Create a rotation matrix around the Y axis.
    pub fn rotation_y(angle: f64) -> Self {
        let c = angle.cos();
        let s = angle.sin();
        Matrix3x3::new([
            [c, 0.0, s],
            [0.0, 1.0, 0.0],
            [-s, 0.0, c],
        ])
    }

    /// Create a rotation matrix around the Z axis.
    pub fn rotation_z(angle: f64) -> Self {
        let c = angle.cos();
        let s = angle.sin();
        Matrix3x3::new([
            [c, -s, 0.0],
            [s, c, 0.0],
            [0.0, 0.0, 1.0],
        ])
    }

    /// Access an element by row and column.
    pub fn get(&self, row: usize, col: usize) -> f64 {
        self.data[row][col]
    }

    /// Set an element by row and column.
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        self.data[row][col] = value;
    }

    /// Multiply this matrix by a vector.
    ///
    /// # AGC Usage
    /// The MXV (Matrix times Vector) instruction transformed vectors
    /// between coordinate frames.
    ///
    /// # Example
    /// ```
    /// use apollo_rust_exercises::{Vector3D, Matrix3x3};
    /// let m = Matrix3x3::identity();
    /// let v = Vector3D::new(1.0, 2.0, 3.0);
    /// let result = m.multiply_vector(&v);
    /// assert_eq!(result, v);
    /// ```
    pub fn multiply_vector(&self, v: &Vector3D) -> Vector3D {
        // TODO: Implement matrix-vector multiplication
        // result[i] = sum over j of (matrix[i][j] * v[j])
        todo!("Implement multiply_vector")
    }

    /// Multiply this matrix by another matrix.
    ///
    /// # Example
    /// ```
    /// use apollo_rust_exercises::Matrix3x3;
    /// let a = Matrix3x3::identity();
    /// let b = Matrix3x3::identity();
    /// let c = a.multiply(&b);
    /// assert_eq!(c, Matrix3x3::identity());
    /// ```
    pub fn multiply(&self, other: &Matrix3x3) -> Matrix3x3 {
        // TODO: Implement matrix-matrix multiplication
        // result[i][j] = sum over k of (self[i][k] * other[k][j])
        todo!("Implement multiply")
    }

    /// Compute the transpose of this matrix.
    ///
    /// The transpose swaps rows and columns.
    /// For rotation matrices, transpose equals inverse.
    pub fn transpose(&self) -> Matrix3x3 {
        // TODO: Implement transpose
        // result[i][j] = self[j][i]
        todo!("Implement transpose")
    }

    /// Compute the determinant of this matrix.
    ///
    /// The determinant tells you:
    /// - If det = 0, the matrix is singular (not invertible)
    /// - If det > 0, the transformation preserves orientation
    /// - If det < 0, the transformation reverses orientation
    /// - |det| is the scale factor for volumes
    pub fn determinant(&self) -> f64 {
        // TODO: Implement determinant calculation
        // For 3x3: det = a(ei-fh) - b(di-fg) + c(dh-eg)
        // where the matrix is:
        // | a b c |
        // | d e f |
        // | g h i |
        todo!("Implement determinant")
    }

    /// Compute the trace (sum of diagonal elements).
    pub fn trace(&self) -> f64 {
        // TODO: Implement trace
        todo!("Implement trace")
    }

    /// Add two matrices element-wise.
    pub fn add(&self, other: &Matrix3x3) -> Matrix3x3 {
        // TODO: Implement matrix addition
        todo!("Implement add")
    }

    /// Subtract another matrix from this one.
    pub fn sub(&self, other: &Matrix3x3) -> Matrix3x3 {
        // TODO: Implement matrix subtraction
        todo!("Implement sub")
    }

    /// Scale all elements by a scalar.
    pub fn scale(&self, scalar: f64) -> Matrix3x3 {
        // TODO: Implement scalar multiplication
        todo!("Implement scale")
    }

    /// Check if this is approximately equal to another matrix.
    pub fn approx_eq(&self, other: &Matrix3x3, epsilon: f64) -> bool {
        for i in 0..3 {
            for j in 0..3 {
                if (self.data[i][j] - other.data[i][j]).abs() > epsilon {
                    return false;
                }
            }
        }
        true
    }
}

// Solutions (only compiled with --features solutions)
#[cfg(feature = "solutions")]
impl Matrix3x3 {
    pub fn multiply_vector_solution(&self, v: &Vector3D) -> Vector3D {
        Vector3D::new(
            self.data[0][0] * v.x + self.data[0][1] * v.y + self.data[0][2] * v.z,
            self.data[1][0] * v.x + self.data[1][1] * v.y + self.data[1][2] * v.z,
            self.data[2][0] * v.x + self.data[2][1] * v.y + self.data[2][2] * v.z,
        )
    }

    pub fn multiply_solution(&self, other: &Matrix3x3) -> Matrix3x3 {
        let mut result = Matrix3x3::zero();
        for i in 0..3 {
            for j in 0..3 {
                for k in 0..3 {
                    result.data[i][j] += self.data[i][k] * other.data[k][j];
                }
            }
        }
        result
    }

    pub fn transpose_solution(&self) -> Matrix3x3 {
        Matrix3x3::new([
            [self.data[0][0], self.data[1][0], self.data[2][0]],
            [self.data[0][1], self.data[1][1], self.data[2][1]],
            [self.data[0][2], self.data[1][2], self.data[2][2]],
        ])
    }

    pub fn determinant_solution(&self) -> f64 {
        let a = self.data[0][0];
        let b = self.data[0][1];
        let c = self.data[0][2];
        let d = self.data[1][0];
        let e = self.data[1][1];
        let f = self.data[1][2];
        let g = self.data[2][0];
        let h = self.data[2][1];
        let i = self.data[2][2];

        a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    const EPSILON: f64 = 1e-10;

    #[test]
    fn test_identity() {
        let m = Matrix3x3::identity();
        assert_eq!(m.get(0, 0), 1.0);
        assert_eq!(m.get(1, 1), 1.0);
        assert_eq!(m.get(2, 2), 1.0);
        assert_eq!(m.get(0, 1), 0.0);
    }

    #[test]
    fn test_multiply_vector_identity() {
        let m = Matrix3x3::identity();
        let v = Vector3D::new(1.0, 2.0, 3.0);
        let result = m.multiply_vector(&v);
        assert!((result.x - 1.0).abs() < EPSILON);
        assert!((result.y - 2.0).abs() < EPSILON);
        assert!((result.z - 3.0).abs() < EPSILON);
    }

    #[test]
    fn test_multiply_vector_rotation() {
        // Rotate unit_x by 90 degrees around Z -> should give unit_y
        let m = Matrix3x3::rotation_z(PI / 2.0);
        let v = Vector3D::unit_x();
        let result = m.multiply_vector(&v);
        assert!((result.x - 0.0).abs() < EPSILON);
        assert!((result.y - 1.0).abs() < EPSILON);
        assert!((result.z - 0.0).abs() < EPSILON);
    }

    #[test]
    fn test_multiply_matrices_identity() {
        let a = Matrix3x3::identity();
        let b = Matrix3x3::identity();
        let c = a.multiply(&b);
        assert!(c.approx_eq(&Matrix3x3::identity(), EPSILON));
    }

    #[test]
    fn test_multiply_matrices() {
        let a = Matrix3x3::new([
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 6.0],
            [7.0, 8.0, 9.0],
        ]);
        let b = Matrix3x3::identity();
        let c = a.multiply(&b);
        assert!(c.approx_eq(&a, EPSILON));
    }

    #[test]
    fn test_transpose() {
        let m = Matrix3x3::new([
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 6.0],
            [7.0, 8.0, 9.0],
        ]);
        let t = m.transpose();
        assert_eq!(t.get(0, 1), 4.0);
        assert_eq!(t.get(1, 0), 2.0);
        assert_eq!(t.get(2, 0), 3.0);
    }

    #[test]
    fn test_transpose_twice() {
        let m = Matrix3x3::new([
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 6.0],
            [7.0, 8.0, 9.0],
        ]);
        let tt = m.transpose().transpose();
        assert!(tt.approx_eq(&m, EPSILON));
    }

    #[test]
    fn test_determinant_identity() {
        let m = Matrix3x3::identity();
        assert!((m.determinant() - 1.0).abs() < EPSILON);
    }

    #[test]
    fn test_determinant() {
        let m = Matrix3x3::new([
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 6.0],
            [7.0, 8.0, 9.0],
        ]);
        // This matrix is singular (rows are linearly dependent)
        assert!((m.determinant() - 0.0).abs() < EPSILON);
    }

    #[test]
    fn test_determinant_rotation() {
        // Rotation matrices have determinant 1
        let r = Matrix3x3::rotation_x(0.5);
        assert!((r.determinant() - 1.0).abs() < EPSILON);
    }

    #[test]
    fn test_trace() {
        let m = Matrix3x3::identity();
        assert!((m.trace() - 3.0).abs() < EPSILON);
    }

    #[test]
    fn test_add() {
        let a = Matrix3x3::identity();
        let b = Matrix3x3::identity();
        let c = a.add(&b);
        assert!((c.get(0, 0) - 2.0).abs() < EPSILON);
        assert!((c.get(1, 1) - 2.0).abs() < EPSILON);
    }

    #[test]
    fn test_scale() {
        let m = Matrix3x3::identity();
        let scaled = m.scale(2.0);
        assert!((scaled.get(0, 0) - 2.0).abs() < EPSILON);
        assert!((scaled.get(1, 1) - 2.0).abs() < EPSILON);
    }

    #[test]
    fn test_rotation_inverse() {
        // For rotation matrices, transpose = inverse
        let r = Matrix3x3::rotation_z(0.7);
        let rt = r.transpose();
        let product = r.multiply(&rt);
        assert!(product.approx_eq(&Matrix3x3::identity(), EPSILON));
    }
}
