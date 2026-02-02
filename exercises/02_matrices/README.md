# Exercise 02: Matrix Mathematics

Matrices are the workhorses of coordinate transformations. They convert vectors between reference frames - essential when your spacecraft is spinning while orbiting a rotating Moon that orbits a rotating Earth.

## Your Mission

Implement the `Matrix3x3` struct in `src/exercises/ex02_matrices.rs`.

## AGC Context

The Apollo spacecraft needed to constantly transform coordinates between:
- **Inertial frame**: Fixed relative to the stars
- **Body frame**: Fixed to the spacecraft
- **Platform frame**: The IMU (Inertial Measurement Unit)
- **Local vertical**: Relative to the surface below

The AGC's MXV (Matrix times Vector) instruction performed these transformations millions of times during each mission.

```agc
# MXV - MATRIX TIMES VECTOR
# TRANSFORMS V FROM ONE COORD SYSTEM TO ANOTHER
#
# CALLING SEQUENCE:
#     VLOAD   V           # LOAD VECTOR TO TRANSFORM
#     MXV     MATRIX      # MULTIPLY BY TRANSFORMATION MATRIX
#     STORE   RESULT      # STORE TRANSFORMED VECTOR
```

## Rust Concepts

### 2D Arrays
```rust
pub data: [[f64; 3]; 3]
```
This is an array of 3 arrays, each containing 3 `f64` values. Rust arrays have fixed size known at compile time.

### Nested Loops
```rust
for i in 0..3 {
    for j in 0..3 {
        // Access element at row i, column j
        result[i][j] = ...
    }
}
```

### Method Chaining
```rust
let result = matrix
    .transpose()
    .multiply(&other)
    .scale(2.0);
```
Methods that return `Self` enable fluent APIs.

## Mathematical Background

### Matrix-Vector Multiplication
$$\begin{bmatrix} a & b & c \\ d & e & f \\ g & h & i \end{bmatrix} \begin{bmatrix} x \\ y \\ z \end{bmatrix} = \begin{bmatrix} ax + by + cz \\ dx + ey + fz \\ gx + hy + iz \end{bmatrix}$$

Each row of the matrix "dots" with the vector.

### Matrix-Matrix Multiplication
$$(AB)_{ij} = \sum_k A_{ik} B_{kj}$$

Element (i,j) of the result is the dot product of row i of A with column j of B.

### Determinant (3x3)
$$\det(A) = a(ei - fh) - b(di - fg) + c(dh - eg)$$

For the matrix:
$$\begin{bmatrix} a & b & c \\ d & e & f \\ g & h & i \end{bmatrix}$$

### Rotation Matrices
Rotation around the Z axis by angle θ:
$$R_z(\theta) = \begin{bmatrix} \cos\theta & -\sin\theta & 0 \\ \sin\theta & \cos\theta & 0 \\ 0 & 0 & 1 \end{bmatrix}$$

## Running Tests

```bash
cargo test ex02 -- --nocapture
```

## Hints

<details>
<summary>Hint 1: Matrix-Vector Multiplication</summary>

Think of each row of the matrix as a vector. The result's i-th component is the dot product of the matrix's i-th row with the input vector.

```rust
Vector3D::new(
    self.data[0][0] * v.x + self.data[0][1] * v.y + self.data[0][2] * v.z,
    self.data[1][0] * v.x + self.data[1][1] * v.y + self.data[1][2] * v.z,
    self.data[2][0] * v.x + self.data[2][1] * v.y + self.data[2][2] * v.z,
)
```
</details>

<details>
<summary>Hint 2: Matrix-Matrix Multiplication</summary>

Use three nested loops. Initialize result to zeros first.

```rust
let mut result = Matrix3x3::zero();
for i in 0..3 {
    for j in 0..3 {
        for k in 0..3 {
            result.data[i][j] += self.data[i][k] * other.data[k][j];
        }
    }
}
```
</details>

<details>
<summary>Hint 3: Transpose</summary>

Swap indices: `result[i][j] = self[j][i]`
</details>

<details>
<summary>Hint 4: Determinant</summary>

Use the rule of Sarrus or cofactor expansion. For 3x3:
```rust
let a = self.data[0][0];
let b = self.data[0][1];
let c = self.data[0][2];
// ... etc
a * (e*i - f*h) - b * (d*i - f*g) + c * (d*h - e*g)
```
</details>

## Did You Know?

The AGC had special "matrix recall" operations that could efficiently load transformation matrices from memory. The most frequently used was REFSMMAT (Reference to Stable Member Matrix), which defined the orientation of the guidance platform.

Astronauts would report "REFSMMAT looks good" after aligning the platform - they were essentially confirming the rotation matrix was correct!

The gimbal lock problem you'll explore in Exercise 11 is intimately connected to how rotation matrices are composed. Three rotations around fixed axes can reach the same orientation multiple ways, but some orderings cause mathematical singularities.
