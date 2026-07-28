//! Entry point for the `functions_signatures` example crate.
//!
//! All educational content lives in the [`functions_signatures`] module
//! (`src/functions_signatures.rs`).  This `main` function calls both
//! functions to show their behaviour at runtime.

pub mod functions_signatures;

use functions_signatures::{add, divide_safe};

fn main() {
    // --- Implicit tail-return example ----------------------------------------
    println!("add(7, 3)              = {}", add(7, 3));   // 10
    println!("add(-4, 10)            = {}", add(-4, 10)); //  6

    // --- Option / early-return example ----------------------------------------
    // Valid division — the guard clause is skipped; returns Some(2.5).
    match divide_safe(10.0, 4.0) {
        Some(result) => println!("divide_safe(10.0, 4.0) = {result:.4}"),
        None         => println!("divide_safe(10.0, 4.0) = undefined"),
    }

    // Division by zero — the guard clause triggers and returns None early.
    match divide_safe(5.0, 0.0) {
        Some(result) => println!("divide_safe(5.0, 0.0)  = {result}"),
        None         => println!("divide_safe(5.0, 0.0)  = undefined (division by zero)"),
    }
}
