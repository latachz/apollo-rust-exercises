# Apollo Rust Exercises

**Learn Rust by implementing the algorithms that landed humans on the Moon.**

This project contains Rustlings-style exercises based on the actual Apollo 11 Guidance Computer (AGC) source code. You'll implement the same mathematical algorithms that guided Neil Armstrong and Buzz Aldrin to the lunar surface on July 20, 1969.

## The Apollo Guidance Computer

The AGC was a marvel of 1960s engineering:
- **2KB RAM, 36KB ROM** - less memory than a modern calculator
- **0.043 MHz** - about 100,000x slower than your phone
- **Assembly language** - every instruction mattered

Despite these constraints, the AGC successfully navigated Apollo missions through complex orbital mechanics, attitude control, and powered descent. The algorithms you'll implement are direct ports from this historic code.

**Original source:** https://github.com/chrislgarry/Apollo-11

## Getting Started

### Prerequisites

- Rust 1.70+ (install via [rustup](https://rustup.rs))
- Basic programming experience (any language)
- No prior Rust knowledge required!

### Setup

```bash
git clone <this-repo>
cd apollo-rust-exercises
cargo build  # This will show errors - that's expected!
```

### Your First Mission: Exercise 00

**The project won't compile initially** - that's intentional! Exercise 00 has 4 compilation errors you must fix to learn basic Rust concepts:

```bash
cargo build
# You'll see 4 errors - read them carefully!
# Open src/exercises/ex00_intro.rs and fix them
# Hints are in exercises/00_intro/README.md
```

Once you fix exercise 00, the project compiles and you can run tests.

### Running Exercises

```bash
# After fixing ex00, run all tests (most will panic with todo!())
cargo test

# Run tests for a specific exercise
cargo test ex01

# Tests call todo!() functions - implement them to make tests pass
```

## Exercise Overview

### Module 1: Rust Fundamentals via Space Math
| # | Exercise | Rust Concepts |
|---|----------|---------------|
| 00 | Mission Briefing | cargo, compiler |
| 01 | Vector Operations | struct, impl, traits |
| 02 | Matrix Mathematics | arrays, methods |
| 03 | Coordinate Transforms | Option, f64 math |

### Module 2: Orbital Mechanics
| # | Exercise | Rust Concepts |
|---|----------|---------------|
| 04 | Orbital Elements | struct validation |
| 05 | Kepler's Equation | Result, loops, errors |
| 06 | State Vectors | Clone, Copy traits |
| 07 | Conic Trajectories | enum, match |

### Module 3: Guidance & Control
| # | Exercise | Rust Concepts |
|---|----------|---------------|
| 08 | Lambert's Problem | closures, iterators |
| 09 | Descent Guidance | builder pattern |
| 10 | Quaternions | generics, From/Into |
| 11 | Gimbal Lock | state machines |

### Module 4: Capstone
| # | Exercise | Rust Concepts |
|---|----------|---------------|
| 12 | Lunar Landing | modules, integration |

## How Exercises Work

Each exercise folder contains:
- `exercise.rs` - Your code with `todo!()` placeholders
- `README.md` - Instructions, algorithm explanation, hints
- Tests that validate your implementation

Replace `todo!()` with your implementation. Tests will pass when correct.

## Historical Context

The code you're implementing comes from two AGC programs:

- **Comanche055** - Command Module software ("Colossus 2A")
- **Luminary099** - Lunar Module software

These were developed by MIT's Instrumentation Laboratory under contract to NASA. The lead software engineer was **Margaret Hamilton**, who coined the term "software engineering."

The original AGC assembly looks like this:
```agc
# LUNAR LANDING GUIDANCE EQUATIONS
# COMPUTE ACCELERATION COMMAND FROM GUIDANCE LAW
        VLOAD   VGU             # LOAD VELOCITY IN GUIDANCE COORDS
        VSL1                    # SHIFT LEFT (SCALE)
        VAD     VDG             # ADD DESIRED VELOCITY
        VXSC    6/TTF           # MULTIPLY BY 6/TIME-TO-FLAME
        ...
```

You'll implement the same logic in clean, modern Rust.

## Learning Path

1. Read each exercise's README carefully
2. Study the original AGC code snippets provided
3. Implement the `todo!()` functions
4. Run tests until they pass
5. Compare with reference solutions (optional)

## License

This project is licensed under the **MIT License** - see [LICENSE](LICENSE) for details.

### Original AGC Code Status

The original Apollo 11 AGC source code is explicitly marked as **public domain** in its
source file headers (`"Copyright: Public domain."`). The algorithms in this project are
inspired by that historic code.

**Important:** This project is NOT affiliated with, endorsed by, or connected to NASA,
MIT, or the Draper Laboratory. This is an independent educational project.

## Acknowledgments

### Original AGC Development
- **NASA** (National Aeronautics and Space Administration)
- **MIT Instrumentation Laboratory** (now Draper Laboratory)
- **Margaret Hamilton** - Director of Software Engineering
- Developed under NASA Contract NAS 9-4065

### Digitization and Preservation
- **[Chris Garry](https://github.com/chrislgarry/Apollo-11)** - Apollo-11 GitHub repository
- **[Ron Burkey](https://www.ibiblio.org/apollo/)** - Virtual AGC Project
- **Paul Fjeld** - Digitization from original hardcopy at MIT Museum
- **Deborah Douglas** - MIT Museum

### Inspiration
- **[Rustlings](https://github.com/rust-lang/rustlings)** - Exercise format inspiration

## Sources

- Original AGC Source: https://github.com/chrislgarry/Apollo-11
- Virtual AGC Project: https://www.ibiblio.org/apollo/
- NASA History: https://www.nasa.gov/mission_pages/apollo/missions/apollo11.html
