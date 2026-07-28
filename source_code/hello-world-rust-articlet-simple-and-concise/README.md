# Hello World Rust — Article Code Examples

Companion code for the article "Your First Rust Program: A Backend Engineer's Hello World".

## What's Inside

| File | Demonstrates |
|------|-------------|
| `src/main.rs` | Module system, control flow, composing a CLI from multiple files |
| `src/variables.rs` | Immutable/mutable bindings, type annotations, shadowing |
| `src/greeter.rs` | Function signatures, `String` vs `&str`, ownership vs borrowing |
| `src/input.rs` | Reading stdin, `Result` type, string trimming |
| `tests/integration.rs` | End-to-end tests using `std::process::Command` |

## Run

```bash
cargo run      # interactive greeter
cargo test     # run all unit + integration tests
```
