//! # Variables Demo
//!
//! Demonstrates core Rust variable concepts:
//! - Immutable `let` bindings (the default)
//! - Mutable `let mut` bindings
//! - Shadowing — redeclaring the same name with a *new* `let`
//! - Shadowing that **changes the type** (impossible with `mut` alone)
//! - `const` for compile-time constants

/// The number of seconds in one hour — a compile-time constant.
///
/// Constants must have an explicit type annotation and may be placed at
/// module scope (unlike `let`, which is expression-scoped).
pub const SECONDS_PER_HOUR: u32 = 60 * 60;

/// Demonstrates a mutable binding that accumulates a total.
///
/// Returns the final accumulated value so callers (and tests) can inspect it.
///
/// ```
/// // Attempting to reassign an *immutable* binding is a compile error:
/// // let x = 5;
/// // x = 10; // error[E0384]: cannot assign twice to immutable variable `x`
/// ```
pub fn demonstrate_mutability() -> u32 {
    // Immutable binding — the value can never change through this name.
    let base: u32 = 100;

    // Mutable binding — we can update `total` as many times as we like.
    let mut total: u32 = base;
    total += 50;
    total += 25;

    // `total` is implicitly returned because it is the last expression
    // (no semicolon).
    total
}

/// Demonstrates **shadowing**: reusing a variable name with a new `let`.
///
/// Each new `let x` creates a *fresh* binding that shadows the previous one
/// in the enclosing scope.  The original binding is not mutated — it is simply
/// unreachable after the shadow takes effect.
pub fn demonstrate_shadowing() -> i32 {
    let x = 5; // first binding: x = 5

    // Shadow x with a new value of the same type.
    let x = x + 1; // second binding: x = 6

    {
        // Inner scope: shadow again — visible only inside these braces.
        let x = x * 2; // x = 12 inside the block
        println!("  Inner scope x: {x}"); // prints 12
    }

    // Back in the outer scope the previous shadow (x = 6) is restored.
    x // returns 6
}

/// Demonstrates shadowing **with a type change**: `&str` → `usize`.
///
/// This is only possible because each `let` creates a completely new binding.
/// If `spaces` were declared `let mut spaces: &str = "   "` the compiler
/// would reject `spaces = spaces.len()` with a type-mismatch error.
pub fn demonstrate_type_shadowing() -> usize {
    // First binding: a string slice.
    let spaces = "   "; // type: &str, value: three spaces

    // Shadow with a different type — now `spaces` holds the *length*.
    let spaces = spaces.len(); // type: usize, value: 3

    spaces // returns 3
}

/// Demonstrates compile-time constants and prints their values.
pub fn demonstrate_const() {
    // Constants are evaluated at compile time and inlined at every use site.
    println!("  SECONDS_PER_HOUR = {SECONDS_PER_HOUR}");

    // Type inference applies to `let`, but `const` always requires a type.
    const MAX_POINTS: u32 = 100_000;
    println!("  MAX_POINTS       = {MAX_POINTS}");
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutability_accumulates_correctly() {
        // 100 (base) + 50 + 25 = 175
        assert_eq!(demonstrate_mutability(), 175);
    }

    #[test]
    fn shadowing_returns_outer_scope_value() {
        // After the inner block closes, x is back to 6 (not 12).
        assert_eq!(demonstrate_shadowing(), 6);
    }

    #[test]
    fn type_shadowing_returns_string_length() {
        // "   " has 3 characters, so `spaces.len()` == 3.
        assert_eq!(demonstrate_type_shadowing(), 3);
    }

    #[test]
    fn const_value_is_correct() {
        assert_eq!(SECONDS_PER_HOUR, 3_600);
    }

    #[test]
    fn const_can_be_used_in_arithmetic() {
        // A day has 24 hours.
        let seconds_per_day = SECONDS_PER_HOUR * 24;
        assert_eq!(seconds_per_day, 86_400);
    }
}
