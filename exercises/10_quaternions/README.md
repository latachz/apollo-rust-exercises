# Exercise 10: Quaternions

"Quaternions came from Hamilton after his really good work had been done, and though beautifully ingenious, have been an unmixed evil to those who have touched them in any way." — Lord Kelvin, 1892

Lord Kelvin was wrong. Quaternions are beautiful, and they saved the Apollo program from gimbal lock.

## Your Mission

Implement quaternion operations in `src/exercises/ex10_quaternions.rs`.

## AGC Context

The AGC primarily used direction cosine matrices (DCMs), but understood the gimbal lock problem. Modern spacecraft use quaternions almost exclusively because they:
- Never have gimbal lock
- Interpolate smoothly (SLERP)
- Use less memory than matrices (4 numbers vs 9)
- Compose efficiently

The Shuttle, ISS, and most modern spacecraft use quaternions for attitude representation.

## Rust Concepts

### Generics and From/Into
```rust
impl From<Quaternion> for Matrix3x3 {
    fn from(q: Quaternion) -> Self {
        q.to_matrix()
    }
}

// Now you can write:
let m: Matrix3x3 = q.into();
```

### Trait Bounds
```rust
fn interpolate<T>(a: T, b: T, t: f64) -> T
where
    T: Copy + Add<Output = T> + Mul<f64, Output = T>,
{
    a * (1.0 - t) + b * t
}
```

### Operator Overloading
```rust
impl Mul for Quaternion {
    type Output = Quaternion;

    fn mul(self, other: Quaternion) -> Quaternion {
        self.multiply(&other)
    }
}

// Now: let q3 = q1 * q2;
```

## Mathematical Background

### What is a Quaternion?
A quaternion is a 4D complex number:
$$q = w + xi + yj + zk$$

Where $i^2 = j^2 = k^2 = ijk = -1$

### Rotation Representation
A unit quaternion $|q| = 1$ represents a rotation:
$$q = \cos\frac{\theta}{2} + \sin\frac{\theta}{2}(u_x i + u_y j + u_z k)$$

Where $\theta$ is the rotation angle and $(u_x, u_y, u_z)$ is the unit axis.

### Quaternion Multiplication (Hamilton Product)
$$(w_1, \vec{v}_1)(w_2, \vec{v}_2) = (w_1 w_2 - \vec{v}_1 \cdot \vec{v}_2, w_1 \vec{v}_2 + w_2 \vec{v}_1 + \vec{v}_1 \times \vec{v}_2)$$

Or component-wise:
```
w = w1*w2 - x1*x2 - y1*y2 - z1*z2
x = w1*x2 + x1*w2 + y1*z2 - z1*y2
y = w1*y2 - x1*z2 + y1*w2 + z1*x2
z = w1*z2 + x1*y2 - y1*x2 + z1*w2
```

### Vector Rotation
To rotate vector $\vec{v}$ by quaternion $q$:
$$\vec{v}' = q \vec{v} q^{-1}$$

Where $\vec{v}$ is treated as a pure quaternion $(0, v_x, v_y, v_z)$.

### SLERP (Spherical Linear Interpolation)
$$\text{slerp}(q_1, q_2, t) = \frac{\sin((1-t)\theta)}{\sin\theta} q_1 + \frac{\sin(t\theta)}{\sin\theta} q_2$$

Where $\theta = \cos^{-1}(q_1 \cdot q_2)$

## Running Tests

```bash
cargo test ex10 -- --nocapture
```

## Hints

<details>
<summary>Hint 1: From Axis-Angle</summary>

```rust
pub fn from_axis_angle(axis: &Vector3D, angle: f64) -> Self {
    let half_angle = angle / 2.0;
    let s = half_angle.sin();
    let n = axis.normalize();

    Quaternion::new(
        half_angle.cos(),
        n.x * s,
        n.y * s,
        n.z * s,
    )
}
```
</details>

<details>
<summary>Hint 2: Magnitude and Normalize</summary>

```rust
pub fn magnitude(&self) -> f64 {
    (self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
}

pub fn normalize(&self) -> Self {
    let m = self.magnitude();
    if m < 1e-12 {
        Quaternion::identity()
    } else {
        Quaternion::new(self.w / m, self.x / m, self.y / m, self.z / m)
    }
}
```
</details>

<details>
<summary>Hint 3: Multiply (Hamilton Product)</summary>

```rust
pub fn multiply(&self, other: &Quaternion) -> Self {
    Quaternion::new(
        self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
        self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
        self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
        self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
    )
}
```
</details>

<details>
<summary>Hint 4: Rotate Vector</summary>

```rust
pub fn rotate_vector(&self, v: &Vector3D) -> Vector3D {
    // Treat v as quaternion (0, vx, vy, vz)
    let v_quat = Quaternion::new(0.0, v.x, v.y, v.z);

    // v' = q * v * q^-1
    let result = self.multiply(&v_quat).multiply(&self.inverse());

    Vector3D::new(result.x, result.y, result.z)
}
```
</details>

<details>
<summary>Hint 5: SLERP</summary>

```rust
pub fn slerp(&self, other: &Quaternion, t: f64) -> Self {
    let mut dot = self.dot(other);

    // If dot < 0, negate one quaternion (shorter path)
    let other = if dot < 0.0 {
        dot = -dot;
        -*other
    } else {
        *other
    };

    // If nearly parallel, use linear interpolation
    if dot > 0.9995 {
        let result = Quaternion::new(
            self.w + t * (other.w - self.w),
            self.x + t * (other.x - self.x),
            self.y + t * (other.y - self.y),
            self.z + t * (other.z - self.z),
        );
        return result.normalize();
    }

    let theta = dot.acos();
    let sin_theta = theta.sin();

    let s1 = ((1.0 - t) * theta).sin() / sin_theta;
    let s2 = (t * theta).sin() / sin_theta;

    Quaternion::new(
        s1 * self.w + s2 * other.w,
        s1 * self.x + s2 * other.x,
        s1 * self.y + s2 * other.y,
        s1 * self.z + s2 * other.z,
    )
}
```
</details>

## Did You Know?

William Rowan Hamilton invented quaternions in 1843 while walking along the Royal Canal in Dublin. He was so excited that he carved the fundamental formula $i^2 = j^2 = k^2 = ijk = -1$ into the stone of Brougham Bridge.

For over a century, quaternions were considered an obscure mathematical curiosity. Then computer graphics and aerospace engineers rediscovered them in the 1980s as the perfect solution to rotation problems.

Today, every smartphone uses quaternions to track its orientation. The IMU (Inertial Measurement Unit) in your phone reports attitude as a quaternion, which is then converted to screen rotation.

The double-cover property of quaternions (both q and -q represent the same rotation) is actually a feature, not a bug - it's related to the fact that rotating 360° is topologically different from not rotating at all (look up the "Dirac belt trick"!).
