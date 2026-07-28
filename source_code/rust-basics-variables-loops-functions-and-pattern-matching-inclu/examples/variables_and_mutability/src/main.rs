//! Entry point for the `variables_and_mutability` example crate.
//!
//! All educational content lives in the [`variables_and_mutability`] module
//! (`src/variables_and_mutability.rs`).  This `main` function calls the
//! helper functions to show their behaviour at runtime.

pub mod variables_and_mutability;

use variables_and_mutability::PLANET_COUNT;

fn main() {
    // --- 1. Immutable binding -------------------------------------------
    // By default every `let` binding is immutable.
    // Attempting `greeting = "Hi";` here would be a compile error.
    let greeting = "Hello, Rust!";
    println!("Greeting : {greeting}");

    // --- 2. Mutable binding --------------------------------------------
    // `mut` allows us to reassign the variable after its initial binding.
    let mut score: u32 = 0;
    println!("Initial score : {score}");
    score += 10; // first update
    score += 5; // second update
    println!("Final score   : {score}"); // expected: 15

    // --- 3. Shadowing --------------------------------------------------
    // We can declare a new `let` binding with the *same name* in the same
    // scope.  The new binding completely replaces the old one — even if the
    // type differs.  Here we turn a string slice into a `usize`.
    let spaces = "   "; // type: &str  (a string of three spaces)
    println!("Spaces (str)  : \"{spaces}\"");
    let spaces = spaces.len(); // type: usize — shadowed!
    println!("Spaces (len)  : {spaces}"); // expected: 3

    // --- 4. Constant ---------------------------------------------------
    println!("Planets       : {PLANET_COUNT}");
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shadowed_spaces_equals_parsed_length() {
        // Replicate the shadowing from main() and assert the final value.
        let spaces = "   ";
        let spaces = spaces.len(); // shadowed: &str → usize
        assert_eq!(spaces, 3, "shadowed `spaces` should equal the string length");
    }

    #[test]
    fn test_mut_score_reaches_expected_value() {
        // Replicate the mutable accumulation from main() and verify the total.
        let mut score: u32 = 0;
        score += 10;
        score += 5;
        assert_eq!(score, 15, "score should be 15 after two additions");
    }

    #[test]
    fn test_const_planet_count() {
        // Constants are accessible anywhere in the crate.
        assert_eq!(PLANET_COUNT, 8);
    }

    #[test]
    fn test_shadowing_changes_type() {
        // Confirm that we can shadow with a different type without compiler errors.
        let value = "42"; // &str
        let value: usize = value.parse().expect("must parse"); // usize
        assert_eq!(value, 42usize);
    }
}
