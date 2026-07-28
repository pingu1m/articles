# Rust Hello World — Article Code Examples

Companion code for the article **"Your First Rust Program: A Practical Hello World Guide"**.

## What's Inside

| Example | Description |
|---|---|
| `Cargo.toml` | Minimal Cargo project manifest showing the `[package]` section |
| `src/main.rs` — `main()` | Variable bindings and `println!` macro with format placeholders |
| `src/main.rs` — `greet()` | Extracting logic into a function that returns a `String` |
| `src/main.rs` — `mod tests` | Built-in unit tests using `#[cfg(test)]` and `assert_eq!` |

## Running

```bash
# Compile
cargo build

# Run
cargo run

# Test
cargo test
```

## Expected Output

```
Hello, Rustacean!
You're learning Rust in 2026. Great choice!
Hello, Rustacean! Welcome to Rust.
```
