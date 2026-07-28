# Implementation Plan

## Examples

### Example 1: hello_greeting
- [x] Create workspace `Cargo.toml`
- [x] Create `examples/hello_greeting/Cargo.toml`
- [x] Create `examples/hello_greeting/src/main.rs` with:
  - `fn greet(name: &str) -> String` function
  - `fn main()` calling `greet` and printing the result
  - `#[cfg(test)] mod tests` with at least one `assert_eq!` test
- [x] Run `cargo check -p hello_greeting`
- [x] Run `cargo test -p hello_greeting`
- [x] Run full workspace build & test
- [x] Create `.done` marker

## Learnings

- The workspace root `Cargo.toml` already existed with `members = ["examples/*"]`,
  so any crate placed under `examples/` is automatically included — no manual
  editing of the workspace manifest was needed.
- Declaring `greet` as `pub fn` lets the doc-test in the `///` comment compile
  correctly (doc-tests treat the crate as an external user).
- Three unit tests cover the happy path, the canonical "World" case, and an
  empty-name edge case, keeping the test suite both educational and thorough.
