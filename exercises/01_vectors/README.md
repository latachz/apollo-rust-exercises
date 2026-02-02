# Exercise 01: Vector Operations

Vectors are the language of space navigation. Every position, velocity, and force in the Apollo guidance system was represented as a 3D vector.

## Your Mission

Implement the `Vector3D` struct in `src/exercises/ex01_vectors.rs` with all its operations.

## AGC Context

The Apollo Guidance Computer stored vectors as three "double precision" values - pairs of 15-bit words giving about 28 bits of precision per component. Operations were implemented as "interpretive" instructions that the AGC's interpreter executed.

From the original AGC code:
```agc
# VECTOR CROSS PRODUCT (VXV)
# COMPUTES CROSS = V1 X V2
#
# V1 AND V2 ARE EACH 3-ELEMENT VECTORS IN DOUBLE PRECISION
# RESULT IS ALSO DOUBLE PRECISION
```

The cross product was critical for:
- Computing orbital angular momentum (r × v)
- Determining thrust direction
- Attitude maneuver calculations

## Rust Concepts

### Structs
```rust
pub struct Vector3D {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
```
Structs group related data. The `pub` keyword makes fields accessible outside the module.

### impl Blocks
```rust
impl Vector3D {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Vector3D { x, y, z }
    }
}
```
Implementation blocks add methods to structs.

### Traits and Operator Overloading
```rust
impl Add for Vector3D {
    type Output = Vector3D;

    fn add(self, other: Vector3D) -> Vector3D {
        // ...
    }
}
```
Traits define shared behavior. `Add`, `Sub`, etc. enable operators like `+` and `-`.

### Derive Macros
```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector3D { ... }
```
- `Debug`: Enables `{:?}` formatting
- `Clone`: Enables `.clone()` method
- `Copy`: Enables implicit copying (for small, simple types)
- `PartialEq`: Enables `==` comparison

## Mathematical Background

### Dot Product
$$a \cdot b = a_x b_x + a_y b_y + a_z b_z = |a| |b| \cos\theta$$

The dot product tells you:
- How "aligned" two vectors are
- The projection of one vector onto another
- Zero if vectors are perpendicular

### Cross Product
$$a \times b = (a_y b_z - a_z b_y, a_z b_x - a_x b_z, a_x b_y - a_y b_x)$$

The cross product produces a vector:
- Perpendicular to both inputs
- With magnitude $|a| |b| \sin\theta$
- Following the right-hand rule

## Running Tests

```bash
cargo test ex01 -- --nocapture
```

## Hints

<details>
<summary>Hint 1: Dot Product</summary>
The dot product is simply: multiply corresponding components and sum them.
```rust
self.x * other.x + self.y * other.y + self.z * other.z
```
</details>

<details>
<summary>Hint 2: Cross Product</summary>
Use the mnemonic "xyzzy" - the pattern cycles through x, y, z:
- x component: y*z' - z*y'
- y component: z*x' - x*z'
- z component: x*y' - y*x'
</details>

<details>
<summary>Hint 3: Magnitude</summary>
The magnitude is the square root of the dot product with itself:
```rust
(self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
```
</details>

<details>
<summary>Hint 4: Normalize Edge Case</summary>
What happens if you try to normalize a zero vector? You'd divide by zero!
Check for this case and return a zero vector instead.
</details>

<details>
<summary>Hint 5: angle_to</summary>
Use the relationship: cos(θ) = (a · b) / (|a| |b|)
Then: θ = acos(...)

Watch out for numerical precision - clamp the value to [-1, 1] before calling acos.
</details>

## Did You Know?

The AGC's vector operations were so fundamental that they had their own op codes. The "interpretive" language included:

- `VAD` - Vector Add
- `VSU` - Vector Subtract
- `VXV` - Vector Cross Product
- `DOT` - Dot Product
- `VXSC` - Vector times Scalar
- `ABVAL` - Absolute Value (magnitude)
- `UNIT` - Normalize to unit vector

You're implementing the same operations that computed the trajectory to the Moon!
