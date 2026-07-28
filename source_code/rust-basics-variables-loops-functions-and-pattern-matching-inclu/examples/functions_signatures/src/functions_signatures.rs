//! # Functions Signatures — module
//!
//! This module covers four key aspects of Rust function signatures:
//!
//! 1. **Typed parameters** – every parameter *must* have an explicit type
//!    annotation; Rust does not infer parameter types.
//! 2. **Tail-expression return** – the last expression in a function body
//!    (no trailing semicolon) is automatically the return value.
//! 3. **Early return** – the `return` keyword exits the function immediately,
//!    which is ideal for guard clauses that handle invalid inputs up front.
//! 4. **`Option<T>` return** – the idiomatic way to express "this computation
//!    might not produce a value" without exceptions or sentinel values.
//!
//! ## Semicolon pitfall
//!
//! Adding a semicolon to the last expression turns it into a *statement*,
//! changing the effective return type from `T` to `()`:
//!
//! ```text
//! fn broken() -> i32 {
//!     42;  // error[E0308]: mismatched types — expected i32, found ()
//! }
//! ```
//!
//! Remove the semicolon (or add an explicit `return`) to fix it.

// ---------------------------------------------------------------------------
// 1. Typed signature + implicit tail return
// ---------------------------------------------------------------------------

/// Adds two 32-bit signed integers and returns their sum.
///
/// The body is a single expression (`a + b`), so it becomes the implicit
/// return value — no `return` keyword needed.
pub fn add(a: i32, b: i32) -> i32 {
    a + b // implicit tail return — no semicolon!
}

// ---------------------------------------------------------------------------
// 2. Early return + Option<T>
// ---------------------------------------------------------------------------

/// Divides `numerator` by `denominator`, returning `None` when the
/// denominator is zero (which would cause a division-by-zero panic).
///
/// The early `return None` acts as a **guard clause**, keeping the happy-path
/// code flat and easy to read.
pub fn divide_safe(numerator: f64, denominator: f64) -> Option<f64> {
    // Early return — guard clause handles the invalid case immediately.
    if denominator == 0.0 {
        return None;
    }
    // Implicit tail return for the happy path.
    Some(numerator / denominator)
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    // --- add() -------------------------------------------------------------

    #[test]
    fn test_add_returns_correct_sum() {
        assert_eq!(add(3, 4), 7);
    }

    #[test]
    fn test_add_with_zero() {
        // Zero is the additive identity — both orders must hold.
        assert_eq!(add(0, 42), 42);
        assert_eq!(add(42, 0), 42);
    }

    #[test]
    fn test_add_negative_numbers() {
        assert_eq!(add(-5, -3), -8);
    }

    #[test]
    fn test_add_positive_and_negative() {
        assert_eq!(add(-4, 10), 6);
    }

    // --- divide_safe() -----------------------------------------------------

    #[test]
    fn test_divide_safe_valid_input_returns_some() {
        let result = divide_safe(10.0, 4.0);
        assert!(result.is_some(), "expected Some for a valid denominator");
        // Floating-point comparison with epsilon tolerance.
        let value = result.unwrap();
        assert!(
            (value - 2.5).abs() < f64::EPSILON,
            "10 / 4 should be 2.5, got {value}"
        );
    }

    #[test]
    fn test_divide_safe_zero_denominator_returns_none() {
        // The guard clause must fire and return None — never panic.
        let result = divide_safe(5.0, 0.0);
        assert!(result.is_none(), "dividing by zero should return None");
    }

    #[test]
    fn test_divide_safe_negative_numerator() {
        assert_eq!(divide_safe(-9.0, 3.0), Some(-3.0));
    }

    #[test]
    fn test_divide_safe_both_negative() {
        // Negative ÷ negative = positive.
        assert_eq!(divide_safe(-8.0, -4.0), Some(2.0));
    }

    #[test]
    fn test_divide_safe_boundary_large_numerator() {
        // Verify behaviour with a large value to confirm no overflow in f64.
        let result = divide_safe(1_000_000.0, 2.0);
        assert_eq!(result, Some(500_000.0));
    }
}
