# Implementation Plan

## Example 1: hello_greeting

Demonstrates defining a function that returns a greeting `String`, calling it
from `main`, and verifying it with `assert_eq!` in a unit test.

### Steps

- [x] Create `examples/hello_greeting/` directory
- [x] Write `examples/hello_greeting/Cargo.toml`
- [x] Write `examples/hello_greeting/src/main.rs` (greet fn + main + test module)
- [x] `cargo check -p hello_greeting` passes
- [x] `cargo test -p hello_greeting` passes
- [x] Run full workspace build & test from root
- [x] Create `.done` marker file

---

## Learnings

- The spec asks for logic in `src/hello_greeting.rs`; because the crate is a
  binary, `src/main.rs` must exist as the entry point. The solution is to
  declare `mod hello_greeting;` in `main.rs` and keep the `greet` function
  plus its `#[cfg(test)]` block in `src/hello_greeting.rs`. Rust then runs
  the tests from that submodule automatically when `cargo test` is executed.
- No external dependencies are needed; `format!` is sufficient for building
  the greeting string idiomatically.
