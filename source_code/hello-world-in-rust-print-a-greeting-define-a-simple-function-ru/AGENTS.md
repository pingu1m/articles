# Implementation Plan

## Examples

### 1. `hello_greeting`
- **Purpose**: Demonstrate defining a function that returns a greeting string, calling it from `main`, and unit-testing it with `assert_eq!`.
- **Location**: `examples/hello_greeting/`

#### Steps
- [x] Create `examples/hello_greeting/` directory
- [x] Create `examples/hello_greeting/Cargo.toml`
- [x] Create `examples/hello_greeting/src/main.rs` with:
  - `fn greet(name: &str) -> String`
  - `fn main()` calling `greet` and printing with `println!`
  - `#[cfg(test)] mod tests` with one `#[test]` using `assert_eq!`
- [x] Run `cargo check -p hello_greeting`
- [x] Run `cargo test -p hello_greeting`

---

## Workspace setup
- [x] Root `Cargo.toml` already present as a Cargo workspace with `members = ["examples/*"]`

---

## Completion gate
- [x] Full workspace `cargo build` passes
- [x] Full workspace `cargo test` passes
- [x] Create `.done` marker file

---

## Learnings
- The workspace root `Cargo.toml` already existed with `members = ["examples/*"]`; no modifications needed.
- Binary crates (`src/main.rs`) support `#[cfg(test)]` inline unit tests exactly like library crates — no separate `lib.rs` required.
- `format!` is the idiomatic way to build owned `String` values from a template; returning `String` (not `&str`) keeps ownership straightforward for callers.
