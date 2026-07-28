//! # Variables and Mutability — module
//!
//! This module demonstrates four foundational Rust variable concepts:
//!
//! 1. **Immutable bindings** – the default; the compiler rejects reassignment.
//! 2. **Mutable bindings** – opt-in with `mut`; the value can be changed.
//! 3. **Shadowing** – re-declaring the same name with `let` in the same scope,
//!    which can even *change the type* of the binding.
//! 4. **Constants** – compile-time values declared with `const`; a type
//!    annotation is always required and they live for the entire program.

/// A compile-time constant — the number of planets in our solar system.
///
/// Constants must be typed, are evaluated at compile time, and can be used
/// anywhere in the crate, including inside tests.
pub const PLANET_COUNT: u32 = 8;

/// Demonstrates immutable vs mutable bindings and returns the final score.
///
/// # Immutable (`let`)
/// Every `let` binding is immutable by default.  Attempting to reassign it is
/// a **compile error**:
///
/// ```text
/// let x = 5;
/// x = 10; // error[E0384]: cannot assign twice to immutable variable `x`
/// ```
///
/// # Mutable (`let mut`)
/// Adding `mut` allows the binding to be updated after its initial value.
pub fn demonstrate_mutability() -> u32 {
    // Immutable binding — the compiler prevents reassignment.
    let _greeting = "Hello, Rust!"; // type inferred as &str

    // Mutable binding — can be updated as many times as needed.
    let mut score: u32 = 0;
    score += 10; // first update
    score += 5;  // second update
    // At this point score == 15.

    score // tail-expression return: the final value of `score`
}

/// Demonstrates variable shadowing and returns the shadowed length.
///
/// Shadowing lets you re-bind the same name with a new `let`.  Unlike `mut`,
/// shadowing can **change the type** of the binding — here `&str` becomes
/// `usize`.  The old binding is no longer accessible after the shadow.
pub fn demonstrate_shadowing() -> usize {
    let spaces = "   ";      // type: &str  (three-space string)
    let spaces = spaces.len(); // type: usize — shadows the previous binding
    // `spaces` is now the integer 3, not the string "   ".

    spaces // tail-expression return
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mut_score_reaches_expected_value() {
        // Mutable accumulation: 0 + 10 + 5 = 15
        assert_eq!(demonstrate_mutability(), 15);
    }

    #[test]
    fn test_shadowed_spaces_equals_string_length() {
        // Shadowing turns the three-space &str into the usize 3.
        assert_eq!(demonstrate_shadowing(), 3);
    }

    #[test]
    fn test_const_planet_count() {
        // Constants are accessible anywhere in the crate.
        assert_eq!(PLANET_COUNT, 8);
    }

    #[test]
    fn test_shadowing_changes_type() {
        // Confirm shadowing can change the type of a binding.
        let value = "42";                            // type: &str
        let value: usize = value.parse().unwrap();  // type: usize (shadowed)
        assert_eq!(value, 42usize);
    }

    #[test]
    fn test_immutable_binding_cannot_be_reassigned() {
        // This comment shows what the compiler would reject:
        //   let x = 5;
        //   x = 10; // error[E0384]: cannot assign twice to immutable variable `x`
        //
        // The test instead verifies the immutable value stays unchanged.
        let x = 5;
        assert_eq!(x, 5);
    }
}
