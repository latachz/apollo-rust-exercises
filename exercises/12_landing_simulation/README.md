# Exercise 12: Lunar Landing Simulation (Capstone)

This is it. The final exercise. You will build a simulation that lands a spacecraft on the Moon using everything you've learned.

## Your Mission

Create a complete lunar landing simulation that:
1. Starts from lunar orbit (15 km altitude)
2. Executes powered descent using the guidance law
3. Lands safely on the Moon

A successful landing means:
- Touchdown with vertical velocity < 2 m/s
- Horizontal velocity < 1 m/s
- Fuel remaining > 0

## What You'll Use

This exercise integrates concepts from all previous exercises:

| Exercise | Concept Used |
|----------|-------------|
| 01 | Vector operations for position, velocity, thrust |
| 02 | Matrix operations for coordinate transforms |
| 03 | Coordinate transforms for landing site |
| 04 | Orbital mechanics for initial conditions |
| 06 | State vector propagation |
| 09 | Guidance equations for descent control |

## Rust Concepts

### Module Organization
```rust
use super::ex01_vectors::Vector3D;
use super::ex09_guidance_equations::GuidanceState;
use crate::helpers::MOON_RADIUS;
```

### Enums for Results
```rust
pub enum LandingResult {
    Success { ... },
    Crash { ... },
    FuelExhausted { ... },
    Timeout { ... },
}
```

### Integration Testing
```rust
#[cfg(test)]
mod tests {
    #[test]
    #[ignore]  // Run with: cargo test -- --ignored
    fn test_full_simulation() {
        // ...
    }
}
```

### Default Trait
```rust
impl Default for SimulationConfig {
    fn default() -> Self {
        SimulationConfig {
            dt: 1.0,
            // ...
        }
    }
}

// Usage:
let config = SimulationConfig::default();
let config = SimulationConfig { dt: 0.5, ..Default::default() };
```

## Simulation Physics

### Equations of Motion
$$\vec{a} = \frac{\vec{F}_{thrust}}{m} + \vec{g}$$

$$\vec{v}_{new} = \vec{v} + \vec{a} \cdot dt$$

$$\vec{r}_{new} = \vec{r} + \vec{v} \cdot dt + \frac{1}{2}\vec{a} \cdot dt^2$$

### Fuel Consumption
$$\dot{m} = \frac{F_{thrust}}{I_{sp} \cdot g_0}$$

Where $g_0 = 9.81$ m/s² (Earth surface gravity, used as reference).

### Safe Landing Criteria
- Altitude ≤ 0
- Vertical velocity magnitude < 2 m/s (0.002 km/s)
- Horizontal velocity magnitude < 1 m/s (0.001 km/s)

## Running the Simulation

```bash
# Run tests (including integration test)
cargo test ex12 -- --nocapture --ignored

# Run in release mode for performance
cargo test ex12 --release -- --nocapture --ignored
```

## Implementation Steps

### Step 1: Initialize State
Create the initial conditions:
- Position: 15 km above surface
- Velocity: Orbital velocity (~1.7 km/s horizontal)
- Mass: Dry mass + fuel
- Target: Landing site coordinates

### Step 2: Main Loop
```rust
while !done {
    let thrust = self.compute_thrust();
    self.apply_thrust(&thrust);
    self.state.time += self.config.dt;
    self.trajectory.push(self.state.clone());

    if self.state.altitude() <= 0.0 {
        done = true;
    }
    if self.state.fuel <= 0.0 {
        done = true;
    }
    if self.state.time >= self.config.max_time {
        done = true;
    }
}
```

### Step 3: Compute Thrust
Convert guidance command to thrust:
```rust
fn compute_thrust(&self) -> Vector3D {
    let guidance_state = GuidanceState::new(
        self.state.position,
        self.state.velocity,
        self.target_position,
    ).with_time_to_go(estimated_time)
     .with_mass(self.state.mass);

    let command = compute_guidance_command(&guidance_state);

    // Convert acceleration to thrust
    let thrust_magnitude = command.acceleration.magnitude() * self.state.mass * 1000.0;
    command.acceleration.normalize().scale(thrust_magnitude)
}
```

### Step 4: Apply Thrust
Update state based on physics:
```rust
fn apply_thrust(&mut self, thrust: &Vector3D) {
    let g = gravity(&self.state.position);
    let accel = thrust.scale(1.0 / (self.state.mass * 1000.0)) + g;

    self.state.velocity = self.state.velocity + accel.scale(self.config.dt);
    self.state.position = self.state.position + self.state.velocity.scale(self.config.dt);

    let mdot = fuel_consumption(thrust.magnitude(), self.config.isp);
    self.state.fuel -= mdot * self.config.dt;
    self.state.mass = self.config.dry_mass + self.state.fuel;
}
```

## Hints

<details>
<summary>Hint 1: Vertical/Horizontal Velocity</summary>

```rust
pub fn vertical_velocity(&self) -> f64 {
    // Radial unit vector (from center)
    let r_hat = self.position.normalize();
    // Project velocity onto radial
    self.velocity.dot(&r_hat)
}

pub fn horizontal_velocity(&self) -> f64 {
    let r_hat = self.position.normalize();
    let v_radial = r_hat.scale(self.velocity.dot(&r_hat));
    let v_horizontal = self.velocity - v_radial;
    v_horizontal.magnitude()
}
```
</details>

<details>
<summary>Hint 2: Landing Detection</summary>

```rust
pub fn has_landed_safely(&self) -> bool {
    let at_surface = self.altitude() <= 0.001;  // Within 1 meter
    let slow_vertical = self.vertical_velocity().abs() < 0.002;  // < 2 m/s
    let slow_horizontal = self.horizontal_velocity() < 0.001;  // < 1 m/s

    at_surface && slow_vertical && slow_horizontal
}

pub fn has_crashed(&self) -> bool {
    let at_surface = self.altitude() <= 0.001;
    let too_fast = self.vertical_velocity().abs() >= 0.002
                || self.horizontal_velocity() >= 0.001;

    at_surface && too_fast
}
```
</details>

<details>
<summary>Hint 3: Initial Conditions</summary>

```rust
impl LandingSimulation {
    pub fn new(config: SimulationConfig) -> Self {
        let r = MOON_RADIUS + config.initial_altitude;

        // Start above landing site
        let position = Vector3D::new(r, 0.0, 0.0);

        // Orbital velocity (tangent to surface)
        let v_mag = config.initial_velocity;
        let velocity = Vector3D::new(0.0, v_mag, 0.0);

        // Target is on surface
        let target_position = Vector3D::new(MOON_RADIUS, 0.0, 0.0);

        let state = LanderState {
            time: 0.0,
            position,
            velocity,
            mass: config.dry_mass + config.fuel_mass,
            fuel: config.fuel_mass,
            throttle: 0.0,
            engines_on: true,
        };

        LandingSimulation {
            config,
            state,
            target_position,
            trajectory: vec![],
        }
    }
}
```
</details>

<details>
<summary>Hint 4: Time-to-Go Estimation</summary>

```rust
fn estimate_ttg(&self) -> f64 {
    let alt = self.state.altitude();
    let vv = self.state.vertical_velocity();

    // Simple estimate based on current descent rate
    if vv < -0.001 {  // Descending
        // Time = distance / speed, with factor for deceleration
        2.0 * alt / (-vv)
    } else {
        // Not descending yet, estimate based on gravity
        (2.0 * alt / (LUNAR_GRAVITY / 1000.0)).sqrt() * 2.0
    }
}
```
</details>

## Did You Know?

Apollo 11's powered descent lasted about 12 minutes. Neil Armstrong took semi-manual control in the final phase because the planned landing site was strewn with boulders.

The famous "1202" and "1201" alarms occurred because the rendezvous radar was inadvertently left on, overloading the computer. The AGC's priority scheduling kept the critical guidance running while dropping less important tasks.

Armstrong landed with about 25 seconds of fuel remaining. The descent engine had to be shut down the moment the contact probes touched the surface - running the engine into the regolith could have caused an explosion.

Buzz Aldrin's first words after touchdown? "Contact light." Then Neil said the famous "Houston, Tranquility Base here. The Eagle has landed."

Congratulations on completing the Apollo Rust Exercises! You've implemented the same algorithms that guided humans to the Moon.
