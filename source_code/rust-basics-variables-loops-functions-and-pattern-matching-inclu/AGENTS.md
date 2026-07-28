# Rust Basics – Implementation Plan

## Overview

Three self-contained Cargo crates, each demonstrating a core Rust concept.
Every crate lives under `examples/<crate_name>/` and is part of the workspace
defined in the root `Cargo.toml`.

| Crate name                 | Key source file                        |
|----------------------------|----------------------------------------|
| `variables_demo`           | `src/variables_demo.rs`                |
| `loops_demo`               | `src/loops_demo.rs`                    |
| `pattern_matching_demo`    | `src/pattern_matching_demo.rs`         |

---

## Example 1 – `variables_demo`

Path: `examples/variables_demo/`

### Steps
- [x] Create `examples/variables_demo/Cargo.toml`
- [x] Create `examples/variables_demo/src/main.rs`
  - Declares `pub mod variables_demo;`
  - Calls demo functions to show output at runtime
- [x] Create `examples/variables_demo/src/variables_demo.rs`
  - Immutable `let` binding
  - Mutable `let mut` binding
  - Shadowing with type change (`&str` → `usize`)
  - `const` declaration
  - Commented-out reassignment showing compiler error
  - Unit tests: shadowed value, mutation, const, type-change
- [x] `cargo check -p variables_demo` passes
- [x] `cargo test -p variables_demo` passes (5 tests)

---

## Example 2 – `loops_demo`

Path: `examples/loops_demo/`

### Steps
- [x] Create `examples/loops_demo/Cargo.toml`
- [x] Create `examples/loops_demo/src/main.rs`
  - Declares `pub mod loops_demo;`
  - Calls demo functions
- [x] Create `examples/loops_demo/src/loops_demo.rs`
  - `loop` with `break` returning a value
  - `while` countdown
  - `for` over a range summing numbers
  - `for` over an iterator
  - Labeled nested `loop` with `break 'outer`
  - Unit tests asserting computed sums and break-return values
- [x] `cargo check -p loops_demo` passes
- [x] `cargo test -p loops_demo` passes (13 tests)

---

## Example 3 – `pattern_matching_demo`

Path: `examples/pattern_matching_demo/`

### Steps
- [x] Create `examples/pattern_matching_demo/Cargo.toml`
- [x] Create `examples/pattern_matching_demo/src/main.rs`
  - Declares `pub mod pattern_matching_demo;`
  - Exercises all pattern-matching techniques at runtime
- [x] Create `examples/pattern_matching_demo/src/pattern_matching_demo.rs`
  - Custom `Coin` enum matched exhaustively
  - `Option` unwrapped with `if let`
  - Tuple destructuring in `match`
  - Match guards (`if` condition in arm)
  - Unit tests for each arm and guard condition
- [x] `cargo check -p pattern_matching_demo` passes
- [x] `cargo test -p pattern_matching_demo` passes (21 tests)

---

## Workspace Gate

- [x] `cargo check --workspace` passes
- [x] `cargo test --workspace` passes (88 tests across 8 crates)
- [x] `.done` file created at workspace root

---

## Learnings

- **`members = ["examples/*"]` glob** – the workspace `Cargo.toml` uses a glob,
  so adding new crates only requires creating their own `Cargo.toml`; no root
  manifest edits needed.
- **Implicit tail return** – the last *expression* (no semicolon) in a function
  body is its return value; adding a semicolon turns it into a statement and
  changes the return type to `()`.
- **Early return with `return`** – useful for guard clauses; exits the function
  immediately with the given value.
- **Unit-return functions** – omitting `-> <Type>` is equivalent to `-> ()`;
  the function returns the unit value automatically.
- **Match guards (`if` after pattern)** – `n if n >= 80` adds an extra boolean
  condition on top of the pattern.
- **Inclusive range patterns (`90..=100`)** – `..=` in a match arm covers both
  endpoints; `..` (exclusive) is not allowed in match patterns.
- **Exhaustive enum matching** – Rust requires every variant to be covered.
- **`if let` vs `match`** – `if let` is syntactic sugar for a one-arm `match`.
- **Shadowing type change** – a new `let` binding is required to change type.
- **Module files vs main.rs** – Rust allows multiple source files per crate;
  the spec requires named module files (`src/<name>.rs`) included via
  `pub mod <name>;` in `main.rs`.
- **`#[derive(Debug, PartialEq, Clone)]` on enums** – needed for printing,
  comparing, and cloning enum values in tests.
