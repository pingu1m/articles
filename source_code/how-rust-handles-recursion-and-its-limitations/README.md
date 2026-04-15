# How Rust Handles Recursion and Its Limitations — Code Examples

Companion code for the article **"How Rust Handles Recursion and Its Limitations"**.

## What's Inside

| Module | What It Demonstrates |
|---|---|
| `src/naive_factorial.rs` | Classic recursion and stack-frame growth; stack overflow on extreme depth |
| `src/tail_recursive_fib.rs` | Tail-recursive Fibonacci; LLVM *may* optimise but Rust gives no TCO guarantee |
| `src/iterative_tree.rs` | Converting recursive BST traversal to an iterative explicit-stack loop |
| `src/trampoline.rs` | Trampoline pattern (`Bounce<T>` enum) for stack-free recursion with `num-bigint` |
| `src/stacker_sum.rs` | Using `stacker::maybe_grow` for automatic heap-backed stack growth |

## Running

```bash
cargo test          # compile and run all 20 tests
cargo check         # type-check only
```

## Dependencies

- `num-bigint` / `num-traits` — arbitrary-precision integers for the trampoline factorial
- `stacker` — runtime stack-segment allocator

## Requirements

- Rust 1.70+ (edition 2021)
