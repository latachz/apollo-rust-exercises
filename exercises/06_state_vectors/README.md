# Exercise 06: State Vectors

Position. Velocity. Six numbers that tell you everything about where you are and where you're going. The state vector is the beating heart of orbital mechanics.

## Your Mission

Implement state vector operations in `src/exercises/ex06_state_vectors.rs`.

## AGC Context

The AGC maintained the spacecraft state vector continuously. It was stored in erasable memory and updated by:
- Integration during coasting phases
- Radar and star sightings
- Tracking data from Houston

From the AGC documentation:
```
THE STATE VECTOR IS THE FUNDAMENTAL QUANTITY.
ALL GUIDANCE COMPUTATIONS DERIVE FROM IT.
```

## Rust Concepts

### Clone and Copy Traits
```rust
#[derive(Debug, Clone, Copy)]
pub struct StateVector {
    pub position: Vector3D,
    pub velocity: Vector3D,
}
```

- **Copy**: Implicit copying (bitwise). For small, simple types.
- **Clone**: Explicit `.clone()` method. For any duplicatable type.

`Copy` implies `Clone`. If a type is `Copy`, it's automatically `Clone`.

### When to Use Copy
```rust
let a = StateVector { ... };
let b = a;  // Copy happens here
// Both a and b are valid!
```

Types should be `Copy` if:
- They're small (like numbers or small structs)
- Copying is cheap and makes semantic sense
- They don't own heap-allocated resources

### Method Signatures with References
```rust
// Takes ownership - caller can't use `state` afterwards
fn propagate(state: StateVector, dt: f64) -> StateVector

// Borrows - caller retains ownership
fn propagate(state: &StateVector, dt: f64) -> StateVector

// For Copy types, both work, but & is idiomatic for "read only"
```

## Mathematical Background

### State Vector
$$\vec{x} = \begin{bmatrix} \vec{r} \\ \vec{v} \end{bmatrix} = \begin{bmatrix} x \\ y \\ z \\ \dot{x} \\ \dot{y} \\ \dot{z} \end{bmatrix}$$

### Equations of Motion
Under two-body gravity:
$$\frac{d\vec{r}}{dt} = \vec{v}$$
$$\frac{d\vec{v}}{dt} = -\frac{\mu}{r^3}\vec{r}$$

### Orbital Energy
$$\varepsilon = \frac{v^2}{2} - \frac{\mu}{r} = -\frac{\mu}{2a}$$

### Angular Momentum
$$\vec{h} = \vec{r} \times \vec{v}$$

Constant for Keplerian motion - orbits stay in a plane!

## Running Tests

```bash
cargo test ex06 -- --nocapture
```

## Hints

<details>
<summary>Hint 1: State Derivative</summary>

```rust
pub fn state_derivative(state: &StateVector, mu: f64) -> StateVector {
    let r = state.position.magnitude();
    let r3 = r * r * r;
    let acc = state.position.scale(-mu / r3);

    StateVector::new(state.velocity, acc)
}
```
</details>

<details>
<summary>Hint 2: Angular Momentum</summary>

```rust
pub fn angular_momentum(state: &StateVector) -> Vector3D {
    state.position.cross(&state.velocity)
}
```
</details>

<details>
<summary>Hint 3: Energy</summary>

```rust
pub fn energy_from_state(state: &StateVector, mu: f64) -> f64 {
    let v_squared = state.velocity.magnitude_squared();
    let r = state.position.magnitude();
    v_squared / 2.0 - mu / r
}
```
</details>

<details>
<summary>Hint 4: Period</summary>

```rust
pub fn period_from_state(state: &StateVector, mu: f64) -> f64 {
    let energy = energy_from_state(state, mu);
    let a = -mu / (2.0 * energy);  // Semi-major axis
    TWO_PI * (a.powi(3) / mu).sqrt()
}
```
</details>

<details>
<summary>Hint 5: Euler Integration</summary>

```rust
pub fn propagate_euler(initial: &StateVector, delta_t: f64, dt: f64, mu: f64) -> StateVector {
    let mut state = *initial;
    let mut t = 0.0;

    while t < delta_t {
        let deriv = state_derivative(&state, mu);
        state = StateVector::new(
            state.position + deriv.position * dt,
            state.velocity + deriv.velocity * dt,
        );
        t += dt;
    }

    state
}
```
</details>

<details>
<summary>Hint 6: Kepler Propagation (Advanced)</summary>

This requires using results from previous exercises:
```rust
pub fn propagate_kepler(initial: &StateVector, delta_t: f64, mu: f64) -> StateVector {
    // 1. Get orbital elements
    let elements = state_to_elements(initial, mu);

    // 2. Compute mean motion
    let n = (mu / elements.semi_major_axis.powi(3)).sqrt();

    // 3. Propagate mean anomaly
    let m0 = true_to_mean_anomaly(elements.true_anomaly, elements.eccentricity);
    let m = (m0 + n * delta_t) % TWO_PI;

    // 4. Solve Kepler's equation
    let solution = solve_kepler(m, elements.eccentricity, 1e-12).unwrap();
    let new_true_anomaly = eccentric_to_true_anomaly(
        solution.eccentric_anomaly,
        elements.eccentricity
    );

    // 5. Convert back to state with new true anomaly
    let new_elements = OrbitalElements { true_anomaly: new_true_anomaly, ..elements };
    elements_to_state(&new_elements, mu)
}
```
</details>

## Did You Know?

The Apollo state vector was updated every 2 seconds during coasting flight. The AGC used a method called "Encke's method" that tracked the difference between the actual trajectory and a reference conic - more efficient than integrating the full state.

During powered flight (engine burns), the state was integrated every 0.1 seconds using the actual measured accelerations from the IMU (Inertial Measurement Unit).

If the state vector ever became too inaccurate, the crew could perform a "P52" - a star sighting procedure that realigned the platform and updated the state. This was one of the most critical skills astronauts learned!
