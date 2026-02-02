# Exercise 05: Kepler's Equation

Johannes Kepler discovered that planets move in ellipses, but he couldn't solve his own equation analytically. 400 years later, we still use numerical iteration - just like the Apollo computer.

## Your Mission

Implement Newton-Raphson iteration in `src/exercises/ex05_keplers_equation.rs` to solve Kepler's equation.

## AGC Context

The AGC solved Kepler's equation countless times per mission. Every time it needed to predict where the spacecraft would be at a future time, it had to solve:

$$M = E - e \sin E$$

From CONIC_SUBROUTINES.agc:
```agc
# KEPLER ITERATION
# GIVEN MEAN ANOMALY AND ECCENTRICITY, FIND ECCENTRIC ANOMALY
#
# USES NEWTON-RAPHSON WITH CAREFUL INITIAL GUESS
# TYPICALLY CONVERGES IN 3-5 ITERATIONS
```

## Rust Concepts

### Custom Error Types
```rust
#[derive(Debug, Clone, PartialEq)]
pub enum KeplerError {
    NoConvergence { iterations: usize, residual: f64 },
    InvalidEccentricity(f64),
    InvalidInput(String),
}
```

Rust enums can hold data, making them perfect for detailed error information.

### Result<T, E>
```rust
pub fn solve_kepler(...) -> Result<KeplerSolution, KeplerError> {
    if eccentricity >= 1.0 {
        return Err(KeplerError::InvalidEccentricity(eccentricity));
    }
    // ... computation ...
    Ok(KeplerSolution { ... })
}
```

### Closures for Higher-Order Functions
```rust
let f = |x: f64| x * x - 2.0;  // A closure that computes x² - 2
let df = |x: f64| 2.0 * x;      // Its derivative

// Pass closures to generic function
newton_raphson(f, df, 1.0, 1e-10, 100)
```

### Generic Functions with Trait Bounds
```rust
pub fn newton_raphson<F, DF>(
    f: F,
    df: DF,
    initial_guess: f64,
    ...
) -> Result<(f64, usize), String>
where
    F: Fn(f64) -> f64,    // f must be callable with f64, returning f64
    DF: Fn(f64) -> f64,   // Same for df
```

## Mathematical Background

### Kepler's Equation
For an elliptical orbit:
$$M = E - e \sin E$$

Where:
- **M** = Mean anomaly (uniformly increasing with time)
- **E** = Eccentric anomaly (geometric quantity)
- **e** = Eccentricity

### Newton-Raphson Method
To solve $f(x) = 0$:

$$x_{n+1} = x_n - \frac{f(x_n)}{f'(x_n)}$$

For Kepler's equation:
- $f(E) = E - e\sin E - M$
- $f'(E) = 1 - e\cos E$
- $E_{n+1} = E_n - \frac{E_n - e\sin E_n - M}{1 - e\cos E_n}$

### Anomaly Conversions
**Eccentric to True anomaly:**
$$\tan\frac{\nu}{2} = \sqrt{\frac{1+e}{1-e}} \tan\frac{E}{2}$$

**Mean anomaly from time:**
$$M = n(t - t_0) = \sqrt{\frac{\mu}{a^3}}(t - t_0)$$

## Running Tests

```bash
cargo test ex05 -- --nocapture
```

## Hints

<details>
<summary>Hint 1: Initial Guess</summary>

A good initial guess speeds convergence:
- For low eccentricity (e < 0.8): Start with E = M
- For high eccentricity: Start with E = π

```rust
let mut e_anom = if eccentricity < 0.8 { m } else { PI };
```
</details>

<details>
<summary>Hint 2: Newton-Raphson Loop</summary>

```rust
for i in 0..MAX_ITERATIONS {
    let f = e_anom - eccentricity * e_anom.sin() - m;
    let df = 1.0 - eccentricity * e_anom.cos();

    if f.abs() < tolerance {
        return Ok(KeplerSolution { ... });
    }

    e_anom -= f / df;
}
```
</details>

<details>
<summary>Hint 3: Eccentric to True Anomaly</summary>

Use atan2 for quadrant-correct results:
```rust
let cos_e = e_anom.cos();
let sin_e = e_anom.sin();
let cos_nu = (cos_e - eccentricity) / (1.0 - eccentricity * cos_e);
let sin_nu = (1.0 - eccentricity * eccentricity).sqrt() * sin_e
    / (1.0 - eccentricity * cos_e);
sin_nu.atan2(cos_nu)
```
</details>

<details>
<summary>Hint 4: True to Mean Anomaly</summary>

Go through eccentric anomaly:
```rust
let ea = true_to_eccentric_anomaly(true_anomaly, eccentricity);
ea - eccentricity * ea.sin()  // This is the mean anomaly
```
</details>

<details>
<summary>Hint 5: Generic Newton-Raphson</summary>

```rust
pub fn newton_raphson<F, DF>(
    f: F,
    df: DF,
    initial_guess: f64,
    tolerance: f64,
    max_iter: usize,
) -> Result<(f64, usize), String>
where
    F: Fn(f64) -> f64,
    DF: Fn(f64) -> f64,
{
    let mut x = initial_guess;

    for i in 0..max_iter {
        let fx = f(x);
        if fx.abs() < tolerance {
            return Ok((x, i));
        }

        let dfx = df(x);
        if dfx.abs() < 1e-15 {
            return Err("Derivative too small".into());
        }

        x -= fx / dfx;
    }

    Err("No convergence".into())
}
```
</details>

## Did You Know?

Kepler's equation looks simple but has tormented astronomers for centuries. No closed-form solution exists - you *must* iterate.

The AGC typically converged in 3-5 iterations. With 64-bit floats, modern implementations often achieve machine precision in under 10 iterations.

The Newton-Raphson method you're implementing is the same algorithm the AGC used, though they worked with 15-bit fixed-point numbers and had to be extremely careful about overflow!

The crew would see the result as the "TIG" (Time of Ignition) countdown or the "TFF" (Time to Free Fall) display - both computed by solving Kepler's equation millions of times over.
