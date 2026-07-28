//! # Functions Demo
//!
//! Demonstrates four function concepts in Rust:
//!
//! 1. **Explicit type signatures** — every parameter and return type is declared.
//! 2. **Implicit return** — the last expression in a block is returned without
//!    a `return` keyword (no trailing semicolon).
//! 3. **Early return / guard clause** — using `return` to exit early when
//!    a precondition is not met (here via `Option`).
//! 4. **Unit return type `()`** — functions that perform side-effects and
//!    return nothing implicitly return `()`.

fn main() {
    // -------------------------------------------------------------------------
    // 1. Implicit return
    // -------------------------------------------------------------------------
    let n = 7;
    println!("square({n}) = {}", square(n));

    // -------------------------------------------------------------------------
    // 2. Early return via guard clause
    // -------------------------------------------------------------------------
    match safe_divide(10.0, 3.0) {
        Some(result) => println!("10 / 3 = {result:.4}"),
        None => println!("division by zero!"),
    }

    match safe_divide(5.0, 0.0) {
        Some(result) => println!("5 / 0 = {result}"),
        None => println!("5 / 0 → division by zero (guard clause triggered)"),
    }

    // -------------------------------------------------------------------------
    // 3. Composing functions / unit return type
    // -------------------------------------------------------------------------
    describe_square(4);
    describe_square(-3);
}

// =============================================================================
// Functions
// =============================================================================

/// Return the square of `n`.
///
/// The body contains a single expression with **no semicolon**: Rust treats the
/// last expression in a block as the implicit return value.
pub fn square(n: i32) -> i32 {
    n * n // implicit return — no `return` keyword, no semicolon
}

/// Divide `a` by `b`, returning `None` if `b` is zero.
///
/// The `return None;` on the first line is an **early return guard clause**:
/// it exits immediately when the precondition (`b != 0`) is not satisfied,
/// avoiding a nested `if/else` for the happy path.
pub fn safe_divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        return None; // early return — guard clause exits the function here
    }

    // Happy path: no `return` keyword; the expression is the implicit return.
    Some(a / b)
}

/// Print a description of `n` and its square.
///
/// Return type is `()` (the *unit type*) — this function is called purely for
/// its side-effect (printing).  Rust functions that don't return a meaningful
/// value implicitly return `()`, so the annotation can be omitted, but
/// writing it out makes the intent explicit.
pub fn describe_square(n: i32) -> () {
    let sq = square(n);
    println!("The square of {n} is {sq}");
}

// =============================================================================
// Tests
// =============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    // --- square -----------------------------------------------------------------

    #[test]
    fn square_of_positive() {
        assert_eq!(square(5), 25);
    }

    #[test]
    fn square_of_zero() {
        assert_eq!(square(0), 0);
    }

    #[test]
    fn square_of_negative() {
        // (-3)² = 9; squaring removes the sign
        assert_eq!(square(-3), 9);
    }

    // --- safe_divide ------------------------------------------------------------

    #[test]
    fn divide_normal_case() {
        let result = safe_divide(10.0, 2.0).expect("should not be None");
        assert!((result - 5.0).abs() < f64::EPSILON);
    }

    #[test]
    fn divide_by_zero_returns_none() {
        // Guard clause must trigger and return None.
        assert_eq!(safe_divide(42.0, 0.0), None);
    }

    #[test]
    fn divide_negative_numerator() {
        let result = safe_divide(-9.0, 3.0).expect("should not be None");
        assert!((result - (-3.0)).abs() < f64::EPSILON);
    }

    // --- describe_square --------------------------------------------------------
    // describe_square() only produces side-effects (println!), so we verify the
    // unit return type and that it runs without panicking.

    #[test]
    fn describe_square_returns_unit() {
        let result: () = describe_square(4);
        assert_eq!(result, ());
    }

    #[test]
    fn describe_square_negative_does_not_panic() {
        describe_square(-7);
    }
}
