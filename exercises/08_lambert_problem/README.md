# Exercise 08: Lambert's Problem

"I want to go from here to there in exactly this much time. What velocity do I need?"

This is Lambert's problem, and it's the foundation of all spacecraft trajectory design.

## Your Mission

Implement Lambert's problem solver in `src/exercises/ex08_lambert_problem.rs`.

## AGC Context

The AGC solved Lambert's problem for:
- **Rendezvous targeting**: Getting the LM back to the Command Module
- **Abort trajectories**: "How do we get home from here?"
- **Midcourse corrections**: Adjusting the trajectory en route to the Moon

From CONIC_SUBROUTINES.agc:
```agc
# LAMBERT SUBROUTINE
# GIVEN R1, R2, AND TRANSFER TIME T
# COMPUTE INITIAL VELOCITY V1 REQUIRED
#
# USES ITERATION ON COTANGENT OF FLIGHT PATH ANGLE (COGA)
```

## Rust Concepts

### Closures
```rust
let f = |x: f64| x * x - 2.0;  // Anonymous function
let result = f(1.5);          // Call it like a regular function
```

### Higher-Order Functions
```rust
pub fn bisection<F>(f: F, a: f64, b: f64, tol: f64) -> Result<f64, String>
where
    F: Fn(f64) -> f64,  // F must be a function from f64 to f64
{
    // Use f(midpoint) to decide which half to keep
}
```

### Iterator Trait
```rust
// Closures work beautifully with iterators
let solutions: Vec<_> = (0..max_revs)
    .filter_map(|revs| solve_with_revs(revs).ok())
    .collect();
```

### Fn vs FnMut vs FnOnce
- `Fn`: Can be called multiple times, doesn't mutate captured variables
- `FnMut`: Can be called multiple times, may mutate captured variables
- `FnOnce`: Can only be called once (consumes captured variables)

## Mathematical Background

### The Problem
Given:
- Initial position **r₁**
- Final position **r₂**
- Time of flight Δt
- Gravitational parameter μ

Find:
- Initial velocity **v₁**
- Final velocity **v₂**

### Lambert's Theorem
The transfer time depends only on:
- Semi-major axis a
- Sum of position magnitudes: r₁ + r₂
- Chord length: c = |r₂ - r₁|

### Transfer Angle
$$\Delta\theta = \cos^{-1}\left(\frac{\vec{r}_1 \cdot \vec{r}_2}{r_1 r_2}\right)$$

But which way around? The "short way" (Δθ < π) or "long way" (Δθ > π)?

### Stumpff Functions
These universal functions handle elliptic, parabolic, and hyperbolic cases uniformly:

$$C(z) = \frac{1 - \cos\sqrt{z}}{z}$$
$$S(z) = \frac{\sqrt{z} - \sin\sqrt{z}}{(\sqrt{z})^3}$$

For z < 0, replace trig functions with hyperbolic.

## Running Tests

```bash
cargo test ex08 -- --nocapture
```

## Hints

<details>
<summary>Hint 1: Transfer Angle</summary>

```rust
pub fn transfer_angle(r1: &Vector3D, r2: &Vector3D, short_way: bool) -> f64 {
    let cos_angle = r1.dot(r2) / (r1.magnitude() * r2.magnitude());
    let angle = cos_angle.clamp(-1.0, 1.0).acos();

    if short_way {
        angle
    } else {
        TWO_PI - angle
    }
}
```
</details>

<details>
<summary>Hint 2: Stumpff Functions</summary>

```rust
pub fn stumpff_c(z: f64) -> f64 {
    if z.abs() < 1e-10 {
        0.5 - z / 24.0 + z * z / 720.0  // Series expansion
    } else if z > 0.0 {
        (1.0 - z.sqrt().cos()) / z
    } else {
        ((-z).sqrt().cosh() - 1.0) / (-z)
    }
}

pub fn stumpff_s(z: f64) -> f64 {
    if z.abs() < 1e-10 {
        1.0 / 6.0 - z / 120.0 + z * z / 5040.0
    } else if z > 0.0 {
        let sqrt_z = z.sqrt();
        (sqrt_z - sqrt_z.sin()) / (sqrt_z * sqrt_z * sqrt_z)
    } else {
        let sqrt_nz = (-z).sqrt();
        (sqrt_nz.sinh() - sqrt_nz) / (sqrt_nz * sqrt_nz * sqrt_nz)
    }
}
```
</details>

<details>
<summary>Hint 3: Bisection</summary>

```rust
pub fn bisection<F>(f: F, mut a: f64, mut b: f64, tolerance: f64) -> Result<f64, String>
where
    F: Fn(f64) -> f64,
{
    let fa = f(a);
    let fb = f(b);

    if fa * fb > 0.0 {
        return Err("Function must have opposite signs at endpoints".into());
    }

    while (b - a).abs() > tolerance {
        let mid = (a + b) / 2.0;
        let fmid = f(mid);

        if fmid * fa < 0.0 {
            b = mid;
        } else {
            a = mid;
        }
    }

    Ok((a + b) / 2.0)
}
```
</details>

<details>
<summary>Hint 4: Lambert Solver Structure</summary>

A simplified approach:
1. Compute geometry (chord, semi-perimeter)
2. Set up time-of-flight function as a function of free parameter (e.g., semi-major axis)
3. Use bisection or Newton to find parameter giving desired TOF
4. Compute velocities from the geometry

The full solution is complex - consider using the "universal variable" formulation.
</details>

## Did You Know?

Johann Heinrich Lambert posed this problem in 1761. It took nearly 200 years before efficient numerical solutions were developed for computers.

The AGC's Lambert solver was one of its most sophisticated routines. It had to handle:
- Prograde and retrograde transfers
- Multiple-revolution solutions
- Edge cases (nearly 180° transfers)

The LM's rendezvous with the Command Module was computed using Lambert's problem. The crew would enter the target position and time, and the AGC would compute exactly when to fire the engine and for how long.

If the Lambert solver failed (due to impossible geometry), the DSKY would display an alarm. Fortunately, mission planners chose trajectories that always had solutions!
