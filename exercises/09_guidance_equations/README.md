# Exercise 09: Descent Guidance Equations

This is the guidance law that landed humans on the Moon. The same equation ran on July 20, 1969, bringing Neil Armstrong and Buzz Aldrin to the Sea of Tranquility.

## Your Mission

Implement the Apollo descent guidance in `src/exercises/ex09_guidance_equations.rs`.

## AGC Context

The powered descent guidance was the most critical software in the LM. It had to:
- Bring the LM from 15 km altitude to the surface
- Do so with limited fuel (about 120 seconds of powered flight)
- Handle crew inputs for landing site redesignation
- Provide smooth, predictable flight for the crew

From LUNAR_LANDING_GUIDANCE_EQUATIONS.agc:
```agc
# GUIDANCE EQUATION (ACTIVE DURING POWERED DESCENT)
#
# ACG = ADG + 6(VDG + VG)/TTF + 12(RDG - RG)/(TTF**2)
#
# WHERE:
#   ACG = COMMANDED ACCELERATION IN GUIDANCE COORDS
#   ADG = DESIRED ACCELERATION (GRAVITY COMPENSATION)
#   VDG = DESIRED VELOCITY (USUALLY ZERO FOR LANDING)
#   VG  = CURRENT VELOCITY (NEGATED IN EQUATION)
#   TTF = TIME TO FLAME-OUT (TIME TO GO)
#   RDG = DESIRED POSITION (LANDING SITE)
#   RG  = CURRENT POSITION
```

## Rust Concepts

### Builder Pattern
```rust
let state = GuidanceState::new(position, velocity, target)
    .with_target_velocity(Vector3D::zero())
    .with_time_to_go(120.0)
    .with_mass(15000.0);
```

Builder pattern allows flexible construction without many constructor overloads.

### Method Chaining
```rust
impl GuidanceState {
    pub fn with_mass(mut self, m: f64) -> Self {
        self.mass = m;
        self  // Return self to enable chaining
    }
}
```

Note: `mut self` takes ownership and returns it, allowing chaining.

### Complex Structs
```rust
pub struct GuidanceState {
    pub position: Vector3D,
    pub velocity: Vector3D,
    // ... more fields
}

pub struct GuidanceCommand {
    pub acceleration: Vector3D,
    pub thrust: f64,
    // ... more fields
}
```

Group related data into meaningful structures.

## Mathematical Background

### The Guidance Law
$$\vec{a}_{cmd} = -\vec{g} + \frac{6(\vec{v}_t - \vec{v})}{T} + \frac{12(\vec{r}_t - \vec{r})}{T^2}$$

Where:
- **g** = local gravity vector
- **v_t** = target velocity (zero for landing)
- **v** = current velocity
- **r_t** = target position (landing site)
- **r** = current position
- **T** = time to go

### Why This Works
This is a polynomial guidance law that ensures:
- Position reaches target at T=0 (the 12/T² term)
- Velocity reaches target at T=0 (the 6/T term)
- Acceleration is continuous and smooth

The coefficients (6 and 12) come from solving the polynomial with boundary conditions.

### Gravity Compensation
The engine must produce thrust equal to:
$$\vec{F} = m(\vec{a}_{cmd} + \vec{g})$$

The guidance law already includes gravity compensation in the equation.

## Running Tests

```bash
cargo test ex09 -- --nocapture
```

## Hints

<details>
<summary>Hint 1: Gravity Calculation</summary>

```rust
pub fn gravity_at_position(position: &Vector3D) -> Vector3D {
    let r = position.magnitude();
    // Surface gravity * (R/r)² = g at altitude
    // g points toward center = -r_hat = -position/r
    let g_magnitude = LUNAR_GRAVITY / 1000.0 * (MOON_RADIUS / r).powi(2);
    position.normalize().scale(-g_magnitude)
}
```
</details>

<details>
<summary>Hint 2: Guidance Equation</summary>

```rust
pub fn compute_acceleration_command(state: &GuidanceState) -> Vector3D {
    let t = state.time_to_go;
    if t < 1e-6 {
        return gravity_at_position(&state.position).scale(-1.0);  // Just hover
    }

    let delta_r = state.target_position - state.position;
    let delta_v = state.target_velocity - state.velocity;
    let g = gravity_at_position(&state.position);

    // a = -g + 6*dv/T + 12*dr/T²
    let term1 = g.scale(-1.0);                    // Gravity compensation
    let term2 = delta_v.scale(6.0 / t);           // Velocity correction
    let term3 = delta_r.scale(12.0 / (t * t));    // Position correction

    term1 + term2 + term3
}
```
</details>

<details>
<summary>Hint 3: Full Guidance Command</summary>

```rust
pub fn compute_guidance_command(state: &GuidanceState) -> GuidanceCommand {
    let acceleration = compute_acceleration_command(state);
    let accel_magnitude = acceleration.magnitude();

    // Thrust = mass * acceleration (convert km/s² to m/s²)
    let thrust = state.mass * accel_magnitude * 1000.0;

    // Throttle is thrust / max_thrust, clamped to [0.1, 1.0]
    let throttle = (thrust / state.max_thrust).clamp(0.1, 1.0);

    // Delta-V remaining (Tsiolkovsky)
    let exhaust_velocity = state.isp * 9.81 / 1000.0;  // km/s
    let delta_v_remaining = exhaust_velocity * (state.mass / 1000.0).ln();  // Simplified

    GuidanceCommand {
        acceleration,
        thrust,
        throttle,
        time_to_go: state.time_to_go,
        delta_v_remaining,
    }
}
```
</details>

<details>
<summary>Hint 4: Time Estimation</summary>

```rust
pub fn estimate_time_to_go(state: &GuidanceState) -> f64 {
    let delta_r = state.target_position - state.position;
    let delta_v = state.target_velocity - state.velocity;

    let distance = delta_r.magnitude();
    let closing_velocity = delta_v.magnitude();

    if closing_velocity < 1e-6 {
        // Not moving toward target, use distance-based estimate
        (2.0 * distance / (LUNAR_GRAVITY / 1000.0)).sqrt()
    } else {
        // Simple estimate: time = 2 * distance / velocity
        2.0 * distance / closing_velocity
    }
}
```
</details>

## Did You Know?

The "1202" alarm that nearly aborted Apollo 11 occurred during powered descent. The guidance equations were running correctly, but the computer was overloaded with radar data.

Margaret Hamilton's priority-based executive software saved the day - it dropped low-priority tasks while keeping the critical guidance running. The landing succeeded with 25 seconds of fuel remaining.

The guidance law you're implementing ran 50 times per second on the AGC. Each cycle:
1. Read IMU data
2. Compute guidance command
3. Send throttle/attitude commands to engines
4. Update state estimate

Neil Armstrong took semi-manual control in the final phase, but the guidance equations were still computing and could have landed automatically if needed. This redundancy was essential - the crew's lives depended on software that couldn't fail.
