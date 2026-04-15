# Rust Recursion Demystified — Code Examples

Companion code for the article **"Rust Recursion Demystified: Stack Mechanics, Limits, and When to Iterate Instead"**.

## What's Inside

| Module | What it demonstrates |
|---|---|
| `factorial.rs` | Classic recursive vs. iterative factorial — stack frame accumulation |
| `tree_depth.rs` | Recursive vs. explicit-stack max-depth on a binary tree |
| `mutual_recursion.rs` | `is_even` / `is_odd` mutual recursion and its stack-depth cost |
| `macro_limit.rs` | `#![recursion_limit]` — a compile-time attribute, not a runtime guard |
| `tail_recursion.rs` | Tail-recursive factorial with accumulator; TCO is **not** guaranteed |

## Running

```bash
cargo test          # run all unit tests
cargo test -- --nocapture   # see println! output during tests
```

## Requirements

- Rust 1.70+ (stable)
- No external runtime dependencies (the `stacker` crate is listed as an optional reference)
