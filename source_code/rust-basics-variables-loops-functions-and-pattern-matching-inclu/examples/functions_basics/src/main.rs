//! # Functions Basics
//!
//! This example covers three key aspects of Rust functions:
//!
//! 1. **Unit return (`()`)** – a function that performs a side-effect and
//!    returns nothing meaningful.
//! 2. **Implicit (tail) return** – the last *expression* in a function body
//!    (no trailing semicolon) is automatically the return value.
//! 3. **Early return** – the `return` keyword exits a function immediately,
//!    useful for guard clauses that handle invalid inputs up front.
//!
//! All three functions live in the [`functions_basics`] module
//! (`src/functions_basics.rs`).

pub mod functions_basics;

use functions_basics::{greet, double, safe_divide};

fn main() {
    // --- 1. Unit-return function -------------------------------------------
    // `greet` returns `()` — it only prints a side-effect.
    greet("Rustacean");

    // --- 2. Implicit tail return -------------------------------------------
    // `double` returns `n * 2` via the final expression (no `return` keyword).
    let result = double(7);
    println!("double(7) = {result}"); // 14

    // --- 3. Early return / guard clause ------------------------------------
    // `safe_divide` returns `None` immediately when b == 0.
    match safe_divide(10, 3) {
        Some(q) => println!("safe_divide(10, 3) = {q}"),         //  3 (integer)
        None    => println!("safe_divide(10, 3) = undefined"),
    }
    match safe_divide(10, 0) {
        Some(q) => println!("safe_divide(10, 0) = {q}"),
        None    => println!("safe_divide(10, 0) = undefined (division by zero)"),
    }
}
