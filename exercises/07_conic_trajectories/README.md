# Exercise 07: Conic Trajectories

Every path through space under gravity is a conic section - a shape you get by slicing a cone. Circle, ellipse, parabola, hyperbola. That's it. That's the entirety of orbital shapes.

## Your Mission

Implement conic trajectory calculations in `src/exercises/ex07_conic_trajectories.rs`.

## AGC Context

The TIME-THETA routine was one of the most-called subroutines in the AGC. Given two positions on an orbit, how long does it take to travel between them?

```agc
# TIME-THETA SUBROUTINE
# COMPUTES TRANSFER TIME BETWEEN TWO TRUE ANOMALIES
#
# HANDLES ELLIPTIC, PARABOLIC, AND HYPERBOLIC CASES
```

The Apollo missions used:
- **Elliptical** orbits around Earth and Moon
- **Hyperbolic** trajectories for Earth departure and Moon approach
- **Near-parabolic** paths during the coasting translunar phase

## Rust Concepts

### Enums for State
```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrajectoryType {
    Circular,
    Elliptical,
    Parabolic,
    Hyperbolic,
}
```

Rust enums are perfect for representing mutually exclusive states.

### Pattern Matching
```rust
match self.trajectory_type() {
    TrajectoryType::Circular => { ... }
    TrajectoryType::Elliptical => { ... }
    TrajectoryType::Parabolic => { ... }
    TrajectoryType::Hyperbolic => { ... }
}
```

The compiler ensures all cases are handled!

### Associated Constants
```rust
impl TrajectoryType {
    pub const CIRCULAR_TOLERANCE: f64 = 1e-10;
}
```

## Mathematical Background

### Conic Equation
$$r = \frac{p}{1 + e\cos\nu}$$

Where:
- **r** = radius
- **p** = semi-latus rectum = a(1-e²)
- **e** = eccentricity
- **ν** = true anomaly

### Trajectory Classification
| Eccentricity | Type | Shape |
|--------------|------|-------|
| e = 0 | Circular | Circle |
| 0 < e < 1 | Elliptical | Closed ellipse |
| e = 1 | Parabolic | Open parabola |
| e > 1 | Hyperbolic | Open hyperbola |

### Vis-Viva Equation
$$v^2 = \mu\left(\frac{2}{r} - \frac{1}{a}\right)$$

### Flight Path Angle
$$\tan\gamma = \frac{e\sin\nu}{1 + e\cos\nu}$$

### Time of Flight (Elliptical)
$$t = \frac{1}{n}\left[(E_2 - e\sin E_2) - (E_1 - e\sin E_1)\right]$$

Where n = √(μ/a³) is mean motion.

## Running Tests

```bash
cargo test ex07 -- --nocapture
```

## Hints

<details>
<summary>Hint 1: Trajectory Classification</summary>

```rust
pub fn trajectory_type(&self) -> TrajectoryType {
    const TOL: f64 = 1e-10;

    if (self.eccentricity - 0.0).abs() < TOL {
        TrajectoryType::Circular
    } else if self.eccentricity < 1.0 - TOL {
        TrajectoryType::Elliptical
    } else if (self.eccentricity - 1.0).abs() < TOL {
        TrajectoryType::Parabolic
    } else {
        TrajectoryType::Hyperbolic
    }
}
```
</details>

<details>
<summary>Hint 2: Radius at Anomaly</summary>

```rust
pub fn radius_at_anomaly(&self, true_anomaly: f64) -> f64 {
    self.semi_latus_rectum / (1.0 + self.eccentricity * true_anomaly.cos())
}
```
</details>

<details>
<summary>Hint 3: Velocity at Radius</summary>

```rust
pub fn velocity_at_radius(&self, radius: f64) -> f64 {
    (self.mu * (2.0 / radius - 1.0 / self.semi_major_axis)).sqrt()
}
```
</details>

<details>
<summary>Hint 4: Flight Path Angle</summary>

```rust
pub fn flight_path_angle(&self, true_anomaly: f64) -> f64 {
    let e = self.eccentricity;
    let nu = true_anomaly;
    (e * nu.sin()).atan2(1.0 + e * nu.cos())
}
```
</details>

<details>
<summary>Hint 5: Time of Flight</summary>

For elliptical case:
```rust
// Convert true anomaly to eccentric anomaly
let e1 = true_to_eccentric_anomaly(nu1, self.eccentricity);
let e2 = true_to_eccentric_anomaly(nu2, self.eccentricity);

// Compute mean anomaly difference
let m1 = e1 - self.eccentricity * e1.sin();
let m2 = e2 - self.eccentricity * e2.sin();
let mut dm = m2 - m1;
if dm < 0.0 { dm += TWO_PI; }

// Mean motion
let n = (self.mu / self.semi_major_axis.powi(3)).sqrt();

dm / n  // Time of flight
```
</details>

## Did You Know?

The Apollo 11 trajectory to the Moon was actually a series of different conics:
1. **Elliptical** - parking orbit around Earth
2. **Hyperbolic** (relative to Earth) - Trans-Lunar Injection
3. **Elliptical** (relative to Moon) - Lunar orbit
4. The same in reverse for the trip home

The genius of the mission design was choosing trajectories that required minimum fuel while maintaining the ability to return safely if something went wrong ("free return trajectory").

The hyperbolic excess velocity (the speed at infinity) for the Moon approach was about 0.9 km/s - that's how fast the spacecraft was going relative to the Moon as it fell into lunar gravity's grip.
