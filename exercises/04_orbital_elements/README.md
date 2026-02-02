# Exercise 04: Orbital Elements

Six numbers can completely describe any orbit. These "orbital elements" tell you the shape, size, and orientation of the path through space.

## Your Mission

Implement orbital element calculations in `src/exercises/ex04_orbital_elements.rs`.

## AGC Context

The DSKY (display/keyboard unit) showed astronauts key orbital parameters:
- **APO** (Apoapsis): Highest point in orbit
- **PERI** (Periapsis): Lowest point in orbit
- **TFF** (Time to Free Fall): When they'd hit the surface if engines failed

From CONIC_SUBROUTINES.agc:
```agc
# APSIDES SUBROUTINE
# GIVEN STATE VECTOR, COMPUTE PERICENTER AND APOCENTER RADII
# ALSO COMPUTES ECCENTRICITY
```

## Rust Concepts

### Structs with Methods
```rust
impl OrbitalElements {
    pub fn periapsis(&self) -> f64 {
        self.semi_major_axis * (1.0 - self.eccentricity)
    }
}
```

### Validation in Constructors
You can validate data when creating structs:
```rust
impl OrbitalElements {
    pub fn new(a: f64, e: f64, ...) -> Result<Self, &'static str> {
        if e < 0.0 {
            return Err("Eccentricity cannot be negative");
        }
        Ok(OrbitalElements { ... })
    }
}
```

### Working with f64::INFINITY
```rust
if self.eccentricity >= 1.0 {
    return f64::INFINITY;  // Parabolic/hyperbolic orbits extend to infinity
}
```

## Orbital Mechanics Background

### The Six Keplerian Elements

1. **Semi-major axis (a)**: Half the longest diameter of the ellipse
2. **Eccentricity (e)**: Shape of the orbit (0 = circle, 0-1 = ellipse)
3. **Inclination (i)**: Tilt relative to reference plane
4. **RAAN (Ω)**: Where the orbit crosses the equator going north
5. **Argument of periapsis (ω)**: Angle from RAAN to closest approach
6. **True anomaly (ν)**: Current position in orbit

### Key Formulas

**Periapsis (closest approach):**
$$r_p = a(1 - e)$$

**Apoapsis (farthest point):**
$$r_a = a(1 + e)$$

**Orbital Period:**
$$T = 2\pi\sqrt{\frac{a^3}{\mu}}$$

**Vis-Viva Equation (velocity at any point):**
$$v = \sqrt{\mu\left(\frac{2}{r} - \frac{1}{a}\right)}$$

**Circular Velocity:**
$$v_{circ} = \sqrt{\frac{\mu}{r}}$$

**Escape Velocity:**
$$v_{esc} = \sqrt{\frac{2\mu}{r}} = \sqrt{2} \cdot v_{circ}$$

## Running Tests

```bash
cargo test ex04 -- --nocapture
```

## Hints

<details>
<summary>Hint 1: Periapsis and Apoapsis</summary>

These are the simple ones:
```rust
pub fn periapsis(&self) -> f64 {
    self.semi_major_axis * (1.0 - self.eccentricity)
}

pub fn apoapsis(&self) -> f64 {
    if self.eccentricity >= 1.0 {
        f64::INFINITY
    } else {
        self.semi_major_axis * (1.0 + self.eccentricity)
    }
}
```
</details>

<details>
<summary>Hint 2: Period</summary>

```rust
pub fn period(&self, mu: f64) -> f64 {
    if self.eccentricity >= 1.0 {
        f64::INFINITY  // Open orbits have no period
    } else {
        use std::f64::consts::PI;
        2.0 * PI * (self.semi_major_axis.powi(3) / mu).sqrt()
    }
}
```
</details>

<details>
<summary>Hint 3: Velocities</summary>

```rust
pub fn circular_velocity(r: f64, mu: f64) -> f64 {
    (mu / r).sqrt()
}

pub fn escape_velocity(r: f64, mu: f64) -> f64 {
    (2.0 * mu / r).sqrt()
}

pub fn vis_viva_velocity(r: f64, a: f64, mu: f64) -> f64 {
    (mu * (2.0 / r - 1.0 / a)).sqrt()
}
```
</details>

<details>
<summary>Hint 4: State to Elements (Advanced)</summary>

This is complex. Key steps:
1. Angular momentum: `h = r.cross(&v)`
2. Node vector: `n = Vector3D::unit_z().cross(&h)`
3. Eccentricity vector: `e_vec = v.cross(&h).scale(1.0/mu) - r.normalize()`
4. Semi-major axis from energy: `a = -mu / (2.0 * energy)` where `energy = v.magnitude_squared()/2.0 - mu/r.magnitude()`

Then compute angles using dot products and `acos`, being careful about quadrants.
</details>

## Did You Know?

Apollo lunar orbits were intentionally elliptical, not circular. The typical parking orbit was:
- Periapsis: ~100 km (60 nautical miles)
- Apoapsis: ~315 km (170 nautical miles)

This saved fuel compared to circularizing, and the low periapsis point was chosen to be over the planned landing site - giving the LM a head start on its descent.

The crew constantly monitored PERI on the DSKY. If periapsis dropped below about 15 km, the spacecraft would hit mountains on the lunar surface!
