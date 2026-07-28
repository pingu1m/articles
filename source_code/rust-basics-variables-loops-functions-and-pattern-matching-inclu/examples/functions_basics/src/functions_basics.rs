//! # Functions Basics — module
//!
//! This module demonstrates the three fundamental shapes a Rust function can
//! take:
//!
//! 1. **Unit (`()`) return** – a function that performs a side-effect and
//!    produces no meaningful value.  In Rust, omitting a return type annotation
//!    (or writing `-> ()`) means the function returns the *unit type* `()`.
//! 2. **Implicit (tail) return** – the last *expression* in the body, written
//!    without a trailing semicolon, is automatically the return value.  No
//!    `return` keyword is required.
//! 3. **Early return** – the `return` keyword exits the function immediately
//!    with a given value, which is useful for guard clauses that handle edge
//!    cases up front and keep the happy-path code flat.

// ---------------------------------------------------------------------------
// 1. Unit-return function
// ---------------------------------------------------------------------------

/// Prints a greeting to standard output and returns nothing (unit `()`).
///
/// Omitting `-> <Type>` from the signature is equivalent to writing `-> ()`.
/// The function exists purely for its side-effect (printing).
pub fn greet(name: &str) {
    // `println!` expands to code that writes to stdout and evaluates to `()`.
    println!("Hello, {}!", name);
    // No explicit `return` — the function returns `()` implicitly.
}

// ---------------------------------------------------------------------------
// 2. Implicit (tail) return
// ---------------------------------------------------------------------------

/// Doubles an integer and returns the result via an implicit tail expression.
///
/// The last line of the body — `n * 2` — has no trailing semicolon, so Rust
/// treats it as the return expression.  This is the idiomatic style; prefer it
/// over `return n * 2;` for simple, single-expression functions.
pub fn double(n: i32) -> i32 {
    n * 2 // implicit tail return — no `return`, no semicolon
}

// ---------------------------------------------------------------------------
// 3. Early return (guard clause)
// ---------------------------------------------------------------------------

/// Divides `a` by `b`, returning `None` when `b` is zero to avoid a panic.
///
/// The `return None` on the first line is an **early return**: it exits
/// immediately for the invalid input, keeping the rest of the function free of
/// nested `if`/`else` branches.  The happy-path result at the end is returned
/// via an implicit tail expression.
pub fn safe_divide(a: i32, b: i32) -> Option<i32> {
    // Guard clause — early return for the invalid case.
    if b == 0 {
        return None;
    }
    // Happy path — implicit tail return.
    Some(a / b)
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    // --- greet() — unit return ---------------------------------------------

    /// `greet` compiles and runs without panicking; it produces no return value.
    #[test]
    fn test_greet_does_not_panic() {
        // We cannot easily capture stdout in a unit test without extra crates,
        // so we simply assert the function completes without panicking.
        greet("World"); // should print "Hello, World!" and return ()
    }

    // --- double() — implicit tail return -----------------------------------

    #[test]
    fn test_double_positive() {
        assert_eq!(double(5), 10);
    }

    #[test]
    fn test_double_negative() {
        assert_eq!(double(-3), -6);
    }

    #[test]
    fn test_double_zero() {
        assert_eq!(double(0), 0);
    }

    // --- safe_divide() — early return / guard clause -----------------------

    #[test]
    fn test_safe_divide_valid_returns_some() {
        assert_eq!(safe_divide(10, 2), Some(5));
    }

    #[test]
    fn test_safe_divide_by_zero_returns_none() {
        assert_eq!(safe_divide(7, 0), None);
    }

    #[test]
    fn test_safe_divide_negative_numerator() {
        assert_eq!(safe_divide(-9, 3), Some(-3));
    }

    #[test]
    fn test_safe_divide_both_negative() {
        assert_eq!(safe_divide(-8, -4), Some(2));
    }
}
