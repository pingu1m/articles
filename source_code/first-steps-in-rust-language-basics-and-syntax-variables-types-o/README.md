# First Steps in Rust — Code Examples

Companion code for the article *First Steps in Rust: A Practical Guide to the Language Basics*.

Each module demonstrates a core Rust concept with a `pub fn run()` entry point and unit tests.

## Modules

| File | Concepts |
|------|----------|
| `src/variables_and_types.rs` | Immutable/mutable bindings, shadowing, type annotations, tuples, arrays |
| `src/functions_and_control_flow.rs` | Function signatures, `if`/`else` expressions, `for` loops, `loop` with `break` |
| `src/ownership.rs` | Move semantics, `Clone`, `Copy` types |
| `src/borrowing.rs` | Immutable references (`&T`), mutable references (`&mut T`), borrow rules |
| `src/structs_and_methods.rs` | Structs, `impl` blocks, associated functions, `Display` trait |
| `src/enums_and_matching.rs` | Enums with data, `match` expressions, `if let` |
| `src/error_handling.rs` | `Result<T, E>`, `Option<T>`, `?` operator, `map_err` |

## Running

```bash
cargo run    # run all demos
cargo test   # run all unit tests
```
