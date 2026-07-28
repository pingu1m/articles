# rust-hello-world-6 — Implementation Plan

## Overview

Three beginner-friendly Rust examples packaged as a Cargo workspace,
demonstrating installation verification, the canonical Hello World, and
`cargo run` vs `cargo build`.

---

## Examples

### Example 1: `verify_install`

**Goal**: Show that `rustc` and `cargo` are available after a `rustup`
installation.

Steps:
- [x] Create `examples/verify_install/Cargo.toml`
- [x] Create `examples/verify_install/src/main.rs` — prints rustc version via `env!` macro and a greeting
- [x] Create `examples/verify_install/tests/integration_test.rs` — assert binary output contains expected string
- [x] `cargo check -p verify_install`
- [x] `cargo test -p verify_install`

---

### Example 2: `hello_world`

**Goal**: The canonical Hello World program in Rust.

Steps:
- [x] Create `examples/hello_world/Cargo.toml`
- [x] Create `examples/hello_world/src/main.rs` — `fn main` + `println!` macro with doc comments
- [x] Create `examples/hello_world/tests/integration_test.rs` — capture stdout and assert it equals `"Hello, world!\n"`
- [x] `cargo check -p hello_world`
- [x] `cargo test -p hello_world`

---

### Example 3: `cargo_run_demo`

**Goal**: Demonstrate `cargo run` vs `cargo build` and reading Cargo compile
output.

Steps:
- [x] Create `examples/cargo_run_demo/Cargo.toml`
- [x] Create `examples/cargo_run_demo/src/main.rs` — prints program name and greeting on two separate lines
- [x] Create `examples/cargo_run_demo/tests/integration_test.rs` — assert both output lines present in order
- [x] `cargo check -p cargo_run_demo`
- [x] `cargo test -p cargo_run_demo`

---

## Workspace setup

- [x] Create root `Cargo.toml` with `[workspace]` listing all three members

---

## Full workspace gate

- [x] `cargo check --workspace`
- [x] `cargo test --workspace`
- [x] Create `.done` marker file

---

## Learnings

- **`CARGO_BIN_EXE_<name>` is the right way to locate binaries in integration
  tests.** An initial approach called `cargo build` from inside each
  integration test. Because Cargo tests run in parallel by default, multiple
  tests raced for the file lock on the build directory, causing one test to
  hang and fail with "No such file or directory" when the binary hadn't landed
  yet. Using `env!("CARGO_BIN_EXE_<name>")` — which Cargo resolves at
  compile time before any tests run — eliminates the race entirely and is the
  idiomatic Rust approach.

- **Workspace glob `members = ["examples/*"]` works well** for this layout,
  picking up all sub-crates automatically without listing each one explicitly.

- **`env!("CARGO_PKG_NAME")` and `env!("CARGO_PKG_VERSION")` are useful
  compile-time macros** for embedding package metadata directly in program
  output without any runtime overhead.
