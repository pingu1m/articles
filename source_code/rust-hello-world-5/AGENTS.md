# rust-hello-world-5 – Implementation Plan

This workspace contains three educational Rust crate examples for a practical
"Hello, World!" article. Each crate lives under `examples/<name>/`.

---

## Example 1: `hello_world`

Demonstrates the minimal `fn main` entry point and the `println!` macro.

### Steps
- [x] Create `examples/hello_world/Cargo.toml`
- [x] Write `examples/hello_world/src/main.rs` with `fn main` + `println!`
- [x] Add `#[cfg(test)]` module that captures output and verifies it
- [x] `cargo check -p hello_world` passes
- [x] `cargo test -p hello_world` passes

---

## Example 2: `hello_name`

Demonstrates variable bindings (`let`) and `println!` format-string interpolation
(`{}` for Display, `{:?}` for Debug).

### Steps
- [x] Create `examples/hello_name/Cargo.toml`
- [x] Write `examples/hello_name/src/main.rs` with `let name` / `let age` bindings
      and two `println!` calls
- [x] Add unit test that asserts a `format!`-produced string equals the expected value
- [x] `cargo check -p hello_name` passes
- [x] `cargo test -p hello_name` passes

---

## Example 3: `hello_broken`

Demonstrates intentional compiler errors (mismatched `println!` placeholders),
shows the expected `cargo build` error output as a comment, then presents the
corrected version.

### Steps
- [x] Create `examples/hello_broken/Cargo.toml`
- [x] Write `examples/hello_broken/src/main.rs` with the broken snippet as a
      comment, cargo error output as a comment, and the corrected compilable code
- [x] Add test that asserts the corrected output string
- [x] `cargo check -p hello_broken` passes
- [x] `cargo test -p hello_broken` passes

---

## Full workspace gate

- [x] `cargo check --workspace` passes
- [x] `cargo test --workspace` passes
- [x] `.done` marker file created

---

## Learnings

<!-- Fill in as work progresses -->

- Rust's `println!` macro writes to stdout, which cannot be easily captured in
  unit tests via a standard `Vec<u8>` writer the way `writeln!` can. The cleanest
  approach is to extract the formatting logic into a helper function that accepts
  a `&mut impl Write` (from `std::io`) and test that helper, rather than trying to
  intercept `println!` output at the process level.
- `#[cfg(test)]` blocks are compiled only during `cargo test`, keeping the binary
  lean for release builds.
- `{:?}` (Debug) vs `{}` (Display): primitive integers implement both; strings
  with `{:?}` include the surrounding quotes, so tests must account for that.
- For `hello_broken`, placing the "broken" code inside a `/*  */` comment block
  keeps the crate compilable while still showing the erroneous code and the
  resulting compiler error message to readers.
