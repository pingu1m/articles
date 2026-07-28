# Implementation Plan

## Overview

Three Rust example crates demonstrating core language concepts for a practical Rust article.
Each lives under `examples/{crate_name}/` and belongs to the Cargo workspace defined at the root.

---

## Example 1: `variables_demo`

**Goal**: Illustrate immutable vs mutable bindings, constants, and shadowing (including type change).

### Steps

- [x] Create `examples/variables_demo/Cargo.toml`
- [x] Create `examples/variables_demo/src/main.rs` with:
  - Immutable binding and commented-out reassignment attempt
  - `mut` binding with reassignment
  - `const` declaration
  - Shadowing that changes type from `&str` → `usize`
- [x] Add `#[cfg(test)]` module asserting shadowed and mutable variable final values
- [x] `cargo check -p variables_demo` passes
- [x] `cargo test -p variables_demo` passes

---

## Example 2: `loops_demo`

**Goal**: Show `loop`/`break`-value, `while` countdown, and `for`/`enumerate` over a slice.

### Steps

- [x] Create `examples/loops_demo/Cargo.toml`
- [x] Create `examples/loops_demo/src/main.rs` with three functions:
  - `find_first_even(nums: &[i32]) -> i32` using `loop`/`break` returning a value
  - `countdown(from: u32)` using `while`
  - `print_indexed(items: &[&str])` using `for` with `enumerate`
- [x] `main()` calls all three with printed output
- [x] Add unit tests asserting return values of each function
- [x] `cargo check -p loops_demo` passes
- [x] `cargo test -p loops_demo` passes

---

## Example 3: `functions_demo`

**Goal**: Show function signatures, implicit return, early-return guard clauses, and `()` return type.

### Steps

- [x] Create `examples/functions_demo/Cargo.toml`
- [x] Create `examples/functions_demo/src/main.rs` with three functions:
  - `square(n: i32) -> i32` — implicit return
  - `safe_divide(a: f64, b: f64) -> Option<f64>` — early return guard clause
  - `describe_square(n: i32)` — composes the two, `()` return type
- [x] `main()` calls all three
- [x] Add unit tests verifying return values and guard-clause behaviour
- [x] `cargo check -p functions_demo` passes
- [x] `cargo test -p functions_demo` passes

---

## Workspace

- [x] Root `Cargo.toml` workspace with `members = ["examples/*"]` (already present)
- [x] `cargo check --workspace` passes
- [x] `cargo test --workspace` passes
- [x] Create `.done` marker file

---

## Learnings

- The workspace `Cargo.toml` already existed with `resolver = "2"` and `members = ["examples/*"]` — no changes needed.
- All three crates compile with zero warnings under Rust edition 2021.
- `#[should_panic(expected = "...")]` requires only a substring match, which is ideal for keeping test annotations concise.
- Functions with `()` return type can be tested by binding the result to `let result: () = ...` to make the unit-return intent explicit in tests.
- `loop { break value; }` is idiomatic when the early-exit point determines the return value; avoids an extra binding + `return`.
