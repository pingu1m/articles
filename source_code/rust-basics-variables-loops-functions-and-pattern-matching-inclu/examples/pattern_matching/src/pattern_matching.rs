//! # Pattern Matching — module
//!
//! This module covers four complementary pattern-matching features in Rust:
//!
//! 1. **`match` on integers with guards** – match an `i32` value using literal
//!    arms plus **match guards** (`if <cond>`) for range-based branches.
//! 2. **`match` on a custom enum** – exhaustive branching over a `Direction`
//!    enum; the compiler rejects any `match` with an uncovered variant.
//! 3. **`if let` shorthand** – concise single-variant matching when only one
//!    arm matters and the rest is a no-op or a simple default.
//! 4. **Non-exhaustive error** – what happens when you forget a variant:
//!
//! ```text
//! match dir {
//!     Direction::North => "Go north",
//!     // error[E0004]: non-exhaustive patterns: `South`, `East`, `West` not covered
//! }
//! ```

use std::f64::consts::PI;

// ---------------------------------------------------------------------------
// 1. Match on integers with match guards
// ---------------------------------------------------------------------------

/// Classifies an integer score into a grade label using `match` plus guards.
///
/// A **match guard** is an extra `if <condition>` after a pattern arm.  The
/// arm only fires when *both* the pattern and the guard are satisfied.  This
/// lets you express range checks without rewriting every possible value:
///
/// ```
/// match score {
///     90..=100  => "A",
///     n if n >= 80 => "B",   // guard: arm fires when n is also ≥ 80
///     …
/// }
/// ```
pub fn classify_score(score: i32) -> &'static str {
    match score {
        // Literal range pattern — covers 90 through 100 inclusive.
        90..=100 => "A",
        // Match guard — the pattern `n` binds the value; the guard `n >= 80`
        // adds an extra condition that must hold for the arm to fire.
        n if n >= 80 => "B",
        // Another guard for the 70–79 range.
        n if n >= 70 => "C",
        // Guard for 60–69.
        n if n >= 60 => "D",
        // Catch-all `_` arm — covers every value not matched above.
        _ => "F",
    }
}

// ---------------------------------------------------------------------------
// 2. Custom enum — cardinal directions
// ---------------------------------------------------------------------------

/// Cardinal compass directions.
///
/// Every `match` on a `Direction` must cover all four variants; the compiler
/// rejects any non-exhaustive match at compile time.
#[derive(Debug, PartialEq, Clone)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

/// Returns a navigation instruction for the given [`Direction`].
///
/// Demonstrates a **fully exhaustive** `match` over an enum.  Each arm
/// produces a different message, and *all* variants are covered — no `_`
/// catch-all is needed (though it would be allowed).
pub fn direction_message(dir: &Direction) -> &'static str {
    match dir {
        Direction::North => "Head north: increasing latitude.",
        Direction::South => "Head south: decreasing latitude.",
        Direction::East  => "Head east: increasing longitude.",
        Direction::West  => "Head west: decreasing longitude.",
    }
}

// ---------------------------------------------------------------------------
// 3. if let shorthand
// ---------------------------------------------------------------------------

/// Returns `true` if the direction is `North`, using `if let` shorthand.
///
/// `if let Direction::North = dir` is syntactic sugar for a `match` that only
/// handles the `North` variant.  Prefer it when you care about exactly one
/// variant and want to ignore the rest cleanly.
pub fn is_north(dir: &Direction) -> bool {
    if let Direction::North = dir {
        true
    } else {
        false
    }
}

// ---------------------------------------------------------------------------
// 4. Shape enum — match on data-carrying variants (bonus)
// ---------------------------------------------------------------------------

/// Represents simple 2-D geometric shapes with data-carrying variants.
#[derive(Debug, PartialEq, Clone)]
pub enum Shape {
    /// A circle defined by its radius.
    Circle(f64),
    /// A rectangle defined by its width and height.
    Rectangle(f64, f64),
}

/// Describes the area of a [`Shape`] as a human-readable string.
pub fn describe_area(shape: &Shape) -> String {
    match shape {
        Shape::Circle(r) => {
            let area = PI * r * r;
            format!("Circle with radius {:.2}: area = {:.4}", r, area)
        }
        Shape::Rectangle(w, h) => {
            let area = w * h;
            format!("Rectangle {w}×{h}: area = {:.4}", area)
        }
    }
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    // --- classify_score() — match on integers with guards ------------------

    #[test]
    fn test_score_100_is_a() {
        assert_eq!(classify_score(100), "A");
    }

    #[test]
    fn test_score_90_is_a() {
        assert_eq!(classify_score(90), "A");
    }

    #[test]
    fn test_score_85_is_b() {
        // Guard `n if n >= 80` fires for 85.
        assert_eq!(classify_score(85), "B");
    }

    #[test]
    fn test_score_75_is_c() {
        assert_eq!(classify_score(75), "C");
    }

    #[test]
    fn test_score_65_is_d() {
        assert_eq!(classify_score(65), "D");
    }

    #[test]
    fn test_score_50_is_f() {
        // Below 60 — falls through to the `_` catch-all.
        assert_eq!(classify_score(50), "F");
    }

    #[test]
    fn test_score_negative_is_f() {
        assert_eq!(classify_score(-1), "F");
    }

    // --- direction_message() — match on enum variants ----------------------

    #[test]
    fn test_north_message() {
        assert_eq!(direction_message(&Direction::North), "Head north: increasing latitude.");
    }

    #[test]
    fn test_south_message() {
        assert_eq!(direction_message(&Direction::South), "Head south: decreasing latitude.");
    }

    #[test]
    fn test_east_message() {
        assert_eq!(direction_message(&Direction::East), "Head east: increasing longitude.");
    }

    #[test]
    fn test_west_message() {
        assert_eq!(direction_message(&Direction::West), "Head west: decreasing longitude.");
    }

    // --- is_north() — if let shorthand -------------------------------------

    #[test]
    fn test_is_north_true_for_north() {
        assert!(is_north(&Direction::North));
    }

    #[test]
    fn test_is_north_false_for_south() {
        assert!(!is_north(&Direction::South));
    }

    #[test]
    fn test_is_north_false_for_east() {
        assert!(!is_north(&Direction::East));
    }

    // --- describe_area() — data-carrying enum variants ---------------------

    #[test]
    fn test_circle_area_is_correct() {
        // π × 5² ≈ 78.5398
        let shape = Shape::Circle(5.0);
        let desc = describe_area(&shape);
        assert!(desc.contains("Circle"), "expected 'Circle' in: {desc}");
        assert!(desc.contains("78.5398"), "expected area in: {desc}");
    }

    #[test]
    fn test_rectangle_area_is_correct() {
        // 4 × 6 = 24
        let shape = Shape::Rectangle(4.0, 6.0);
        let desc = describe_area(&shape);
        assert!(desc.contains("Rectangle"), "expected 'Rectangle' in: {desc}");
        assert!(desc.contains("24.0000"), "expected area 24.0000 in: {desc}");
    }
}
