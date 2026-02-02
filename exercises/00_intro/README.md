# Exercise 00: Mission Briefing

Welcome aboard, astronaut! Before you can navigate to the Moon, you need to understand your instruments - in this case, the Rust compiler.

## Your Mission

Fix the **4 compilation errors** in `src/exercises/ex00_intro.rs`. Each error teaches a fundamental Rust concept.

Run `cargo build` to see the errors, then fix them one by one.

## The Errors

1. **Error 1: Expression vs Statement** - What's wrong with that semicolon?
2. **Error 2: Non-exhaustive match** - What if someone passes an unknown engine?
3. **Error 3: Type mismatch** - The return type is `Option<MissionPhase>`...
4. **Error 4: Immutability** - Rust variables are immutable by default!

## AGC Context

The Apollo Guidance Computer (AGC) had to be **extremely reliable**. A single bug could strand astronauts 240,000 miles from Earth with no way home. The software team, led by Margaret Hamilton, developed rigorous practices to prevent errors.

Rust's compiler serves a similar purpose - it's famously strict, catching bugs at compile time rather than runtime. When the Rust compiler complains, it's protecting you from potential disasters.

## Rust Concepts

### 1. Expressions vs Statements
In Rust, expressions return values, statements don't:
```rust
let x = 5;        // Statement (ends with ;)
let y = { 5 };    // Expression block returns 5
let z = { 5; };   // Returns () because of semicolon!
```

Functions return the last expression (no semicolon) or use `return`:
```rust
fn add(a: i32, b: i32) -> i32 {
    a + b  // No semicolon - this is returned
}
```

### 2. Exhaustive Pattern Matching
The `match` expression must handle ALL possible cases:
```rust
match value {
    "a" => 1,
    "b" => 2,
    _ => 0,  // Wildcard catches everything else
}
```

### 3. Option Type
`Option<T>` represents a value that might not exist:
```rust
Some(value)  // Has a value
None         // No value
```

### 4. Mutability
Variables are immutable by default. Use `mut` to make them mutable:
```rust
let x = 5;      // Immutable
let mut y = 5;  // Mutable - can be changed
y = 10;         // OK
```

## Running the Exercise

```bash
# See the errors
cargo build

# After fixing, run the tests
cargo test ex00
```

## Hints

<details>
<summary>Hint 1: Semicolon Problem</summary>

The function should return `velocity * time`, but there's a semicolon turning the expression into a statement. Remove it!

```rust
// Wrong:
velocity * time;  // Returns () due to semicolon

// Right:
velocity * time   // Returns the product
```
</details>

<details>
<summary>Hint 2: Non-exhaustive Match</summary>

Add a wildcard arm to handle unknown engine names:
```rust
match engine {
    "SPS" => 91000.0,
    "DPS" => 45000.0,
    "APS" => 16000.0,
    _ => 0.0,  // Add this!
}
```
</details>

<details>
<summary>Hint 3: Missing Some()</summary>

One match arm returns `MissionPhase::Return` directly, but the function returns `Option<MissionPhase>`. Wrap it:
```rust
MissionPhase::Ascent => Some(MissionPhase::Return),
```
</details>

<details>
<summary>Hint 4: Mutability</summary>

Add `mut` to make the variable mutable:
```rust
let mut result = 0.0;
result = final_velocity - initial_velocity;
```

Or better yet, just compute it directly:
```rust
let result = final_velocity - initial_velocity;
```
</details>

## Did You Know?

The Apollo 11 landing almost failed due to computer alarms. At 30,000 feet above the Moon's surface, the AGC began flashing "1202" and "1203" alarms - executive overflow errors. The software's priority scheduling saved the mission by dropping low-priority tasks while keeping critical guidance running.

When you see Rust compiler errors, remember: better to catch problems on the ground than in lunar orbit!
