# Exercise 11: Gimbal Lock Avoidance

"Houston, we have a problem with the IMU. The middle gimbal is approaching 90 degrees."

Gimbal lock nearly cost astronauts their lives. Understanding it is essential for anyone working with 3D rotations.

## Your Mission

Implement gimbal lock detection and avoidance in `src/exercises/ex11_gimbal_lock.rs`.

## AGC Context

The Apollo spacecraft used a 3-gimbal Inertial Measurement Unit (IMU). When the middle gimbal approached 90°, two gimbals became aligned and the system lost a degree of freedom.

From GIMBAL_LOCK_AVOIDANCE.agc:
```agc
# GIMBAL LOCK OCCURS WHEN MIDDLE GIMBAL ANGLE APPROACHES 90 DEGREES.
# WHEN ABS(MGA) EXCEEDS 60 DEGREES, WARNING LIGHT COMES ON.
# WHEN ABS(MGA) EXCEEDS 70 DEGREES, OPERATOR MUST TAKE ACTION.
#
# SOLUTIONS:
#   1. MANEUVER SPACECRAFT TO REDUCE MGA
#   2. PERFORM "GIMBAL FLIP" TO RESET ANGLES
```

Apollo 11 came close to gimbal lock during translunar coast. The crew had to perform a special maneuver to move away from the dangerous orientation.

## Rust Concepts

### Enums with Data (Sum Types)
```rust
pub enum AttitudeState {
    Normal { roll: f64, pitch: f64, yaw: f64 },
    Warning { roll: f64, pitch: f64, yaw: f64, middle_gimbal_angle: f64 },
    GimbalLock { quaternion: Quaternion },
}
```

Each variant can hold different data - perfect for state machines!

### Pattern Matching with Enums
```rust
match state {
    AttitudeState::Normal { roll, pitch, yaw } => {
        // Use roll, pitch, yaw
    }
    AttitudeState::Warning { middle_gimbal_angle, .. } => {
        // Use middle_gimbal_angle, ignore others with ..
    }
    AttitudeState::GimbalLock { quaternion } => {
        // Use quaternion
    }
}
```

### State Machine Pattern
```rust
impl AttitudeState {
    pub fn update(&mut self, ...) {
        *self = match self {
            AttitudeState::Normal { .. } if near_lock() => {
                AttitudeState::Warning { .. }
            }
            AttitudeState::Warning { .. } if too_close() => {
                AttitudeState::GimbalLock { .. }
            }
            _ => return,  // No change
        };
    }
}
```

### The `matches!` Macro
```rust
pub fn is_in_gimbal_lock(&self) -> bool {
    matches!(self, AttitudeState::GimbalLock { .. })
}
```

## Mathematical Background

### What is Gimbal Lock?

A gimbal is a pivoted support that allows rotation around one axis. Three gimbals in sequence can represent any orientation - but there's a catch.

When the middle gimbal reaches 90°, the inner and outer gimbals become parallel. They now rotate around the same axis, and one degree of freedom is lost.

### Euler Angle Singularity

With Euler angles (roll, pitch, yaw), gimbal lock occurs at pitch = ±90°.

At pitch = 90°:
- Roll and yaw both rotate around the same axis
- Infinite combinations of (roll, yaw) give the same orientation
- Small changes in orientation require large changes in angles

### The Solution: Quaternions

Quaternions don't have this singularity! They smoothly represent all orientations.

The tradeoff:
- Euler angles: Intuitive but have gimbal lock
- Quaternions: Singularity-free but less intuitive
- DCMs: Singularity-free but use more memory

Modern systems typically:
1. Store attitude as quaternion
2. Convert to Euler angles only for display

### Gimbal Lock Susceptibility

$$S = \sin^2(\text{pitch})$$

Where S ranges from 0 (no susceptibility at pitch=0) to 1 (full lock at pitch=±90°).

## Running Tests

```bash
cargo test ex11 -- --nocapture
```

## Hints

<details>
<summary>Hint 1: Gimbal Lock Detection</summary>

```rust
pub fn is_near_gimbal_lock(&self, threshold: f64) -> bool {
    let lock_angle = PI / 2.0;  // 90 degrees
    let distance = (self.middle.abs() - lock_angle).abs();
    distance < threshold
}

pub fn distance_to_gimbal_lock(&self) -> f64 {
    let lock_angle = PI / 2.0;
    (lock_angle - self.middle.abs()).abs()
}
```
</details>

<details>
<summary>Hint 2: Susceptibility</summary>

```rust
pub fn gimbal_lock_susceptibility(pitch: f64) -> f64 {
    pitch.sin().powi(2)
}
```
</details>

<details>
<summary>Hint 3: State Machine Update</summary>

```rust
pub fn update(&mut self, warning_threshold: f64, lock_threshold: f64) {
    *self = match self {
        AttitudeState::Normal { roll, pitch, yaw } => {
            let distance = (PI / 2.0 - pitch.abs()).abs();
            if distance < lock_threshold {
                AttitudeState::GimbalLock {
                    quaternion: Quaternion::from_euler(*roll, *pitch, *yaw),
                }
            } else if distance < warning_threshold {
                AttitudeState::Warning {
                    roll: *roll,
                    pitch: *pitch,
                    yaw: *yaw,
                    middle_gimbal_angle: *pitch,
                }
            } else {
                return;  // Stay in Normal
            }
        }
        AttitudeState::Warning { roll, pitch, yaw, .. } => {
            let distance = (PI / 2.0 - pitch.abs()).abs();
            if distance < lock_threshold {
                AttitudeState::GimbalLock {
                    quaternion: Quaternion::from_euler(*roll, *pitch, *yaw),
                }
            } else if distance > warning_threshold {
                AttitudeState::Normal {
                    roll: *roll,
                    pitch: *pitch,
                    yaw: *yaw,
                }
            } else {
                return;
            }
        }
        AttitudeState::GimbalLock { quaternion } => {
            let (roll, pitch, yaw) = quaternion.to_euler();
            let distance = (PI / 2.0 - pitch.abs()).abs();
            if distance > warning_threshold {
                AttitudeState::Normal { roll, pitch, yaw }
            } else if distance > lock_threshold {
                AttitudeState::Warning {
                    roll, pitch, yaw,
                    middle_gimbal_angle: pitch,
                }
            } else {
                return;
            }
        }
    };
}
```
</details>

<details>
<summary>Hint 4: Conversion to Quaternion</summary>

```rust
pub fn as_quaternion(&self) -> Quaternion {
    match self {
        AttitudeState::Normal { roll, pitch, yaw } |
        AttitudeState::Warning { roll, pitch, yaw, .. } => {
            Quaternion::from_euler(*roll, *pitch, *yaw)
        }
        AttitudeState::GimbalLock { quaternion } => *quaternion,
    }
}
```
</details>

## Did You Know?

The Apollo 13 crew had to manually maintain attitude to avoid gimbal lock while conserving power. With the guidance computer mostly shut down, they used the Earth and Sun as visual references.

Jim Lovell later said gimbal lock was one of his biggest concerns during the emergency - losing attitude reference in deep space would have been fatal.

Modern spacecraft avoid the issue entirely by using:
- Quaternion-based attitude representation
- Star trackers that directly output quaternions
- Reaction wheels that can rotate in any direction

The International Space Station uses Control Moment Gyroscopes (CMGs) for attitude control, with a quaternion-based guidance system that never has to worry about gimbal lock.

Video game engines face the same issue! Unity, Unreal, and others use quaternions internally, converting to Euler angles only for the inspector UI. If you've ever seen a game character's arm flip wildly, you've witnessed gimbal lock in action.
