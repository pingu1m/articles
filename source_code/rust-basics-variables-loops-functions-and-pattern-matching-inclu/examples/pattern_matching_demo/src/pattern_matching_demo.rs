//! # Pattern Matching Demo
//!
//! Demonstrates Rust's rich pattern-matching system:
//!
//! | Feature                  | Shown in                              |
//! |--------------------------|---------------------------------------|
//! | `match` on an enum       | `describe_coin`                       |
//! | `match` with guards      | `score_grade`                         |
//! | Tuple destructuring      | `describe_point`                      |
//! | `if let` on `Option`     | `find_first_even`                     |
//! | `Option` in match arms   | `safe_increment`                      |

// ─────────────────────────────────────────────────────────────────────────────
// Data types
// ─────────────────────────────────────────────────────────────────────────────

/// A US coin with four variants.
///
/// Deriving `Debug` lets us print it with `{:?}`.
/// Deriving `PartialEq` lets us compare coins in tests.
/// Deriving `Clone` allows us to copy values out of a collection.
#[derive(Debug, PartialEq, Clone)]
pub enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

// ─────────────────────────────────────────────────────────────────────────────
// Functions
// ─────────────────────────────────────────────────────────────────────────────

/// Returns the value in cents of a [`Coin`].
///
/// This `match` is **exhaustive**: Rust will refuse to compile if any variant
/// of `Coin` is left out of the arms.
pub fn describe_coin(coin: &Coin) -> u32 {
    match coin {
        Coin::Penny   => 1,
        Coin::Nickel  => 5,
        Coin::Dime    => 10,
        Coin::Quarter => 25,
    }
}

/// Converts a numeric score into a letter grade using **match guards**.
///
/// A match guard is an extra `if <condition>` on an arm that must be true
/// for that arm to fire.  The pattern before the guard still matches first;
/// the guard provides an additional boolean check.
///
/// # Panics
/// Does not panic; the `_` catch-all covers every remaining value.
pub fn score_grade(score: u32) -> &'static str {
    match score {
        // Inclusive range pattern — covers 90, 91, …, 100.
        90..=100 => "A",
        // A plain variable pattern `n` binds the value; the guard `if n >= 80`
        // narrows the arm to scores in [80, 89].
        n if n >= 80 => "B",
        n if n >= 70 => "C",
        n if n >= 60 => "D",
        // `_` is the wildcard catch-all — matches any remaining value without
        // binding it to a name.
        _ => "F",
    }
}

/// Describes the position of a 2-D point using **tuple destructuring**.
///
/// `match` can destructure tuples directly in the pattern, binding each
/// component to a name (or ignoring it with `_`).
pub fn describe_point(x: i32, y: i32) -> &'static str {
    match (x, y) {
        (0, 0) => "origin",
        (x, 0) if x != 0 => "on x-axis",
        (0, y) if y != 0 => "on y-axis",
        _                 => "somewhere in the plane",
    }
}

/// Finds the first even number in a slice using **`if let`** inside a loop.
///
/// `if let` is syntactic sugar for a one-arm `match`; it is the idiomatic
/// choice when only one pattern matters and the rest is a no-op.
///
/// Here we use it to unwrap a `Some` returned by the `checked_rem` call
/// without having to write a full `match`.
pub fn find_first_even(numbers: &[u32]) -> Option<u32> {
    for &n in numbers {
        // `if let Some(0) = …` matches *only* when the remainder is exactly 0.
        if let Some(0) = n.checked_rem(2) {
            return Some(n);
        }
    }
    None
}

/// Increments the value inside an `Option<i32>` if it is `Some`,
/// or returns `None` unchanged.
///
/// Demonstrates that `match` arms can return owned values by constructing
/// a new `Some(val + 1)` rather than mutating.
pub fn safe_increment(opt: Option<i32>) -> Option<i32> {
    match opt {
        Some(val) => Some(val + 1),
        None      => None,
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    // --- describe_coin ---

    #[test]
    fn penny_is_one_cent() {
        assert_eq!(describe_coin(&Coin::Penny), 1);
    }

    #[test]
    fn nickel_is_five_cents() {
        assert_eq!(describe_coin(&Coin::Nickel), 5);
    }

    #[test]
    fn dime_is_ten_cents() {
        assert_eq!(describe_coin(&Coin::Dime), 10);
    }

    #[test]
    fn quarter_is_twenty_five_cents() {
        assert_eq!(describe_coin(&Coin::Quarter), 25);
    }

    // --- score_grade ---

    #[test]
    fn grade_a_at_100() {
        assert_eq!(score_grade(100), "A");
    }

    #[test]
    fn grade_a_at_90() {
        assert_eq!(score_grade(90), "A");
    }

    #[test]
    fn grade_b_at_89() {
        assert_eq!(score_grade(89), "B");
    }

    #[test]
    fn grade_b_at_80() {
        assert_eq!(score_grade(80), "B");
    }

    #[test]
    fn grade_c_at_75() {
        assert_eq!(score_grade(75), "C");
    }

    #[test]
    fn grade_d_at_60() {
        assert_eq!(score_grade(60), "D");
    }

    #[test]
    fn grade_f_at_59() {
        assert_eq!(score_grade(59), "F");
    }

    #[test]
    fn grade_f_at_zero() {
        assert_eq!(score_grade(0), "F");
    }

    // --- describe_point ---

    #[test]
    fn origin_point() {
        assert_eq!(describe_point(0, 0), "origin");
    }

    #[test]
    fn point_on_x_axis() {
        assert_eq!(describe_point(3, 0), "on x-axis");
    }

    #[test]
    fn point_on_y_axis() {
        assert_eq!(describe_point(0, -5), "on y-axis");
    }

    #[test]
    fn point_in_plane() {
        assert_eq!(describe_point(3, 4), "somewhere in the plane");
    }

    // --- find_first_even ---

    #[test]
    fn finds_first_even_in_mixed_slice() {
        assert_eq!(find_first_even(&[1, 3, 4, 7, 8]), Some(4));
    }

    #[test]
    fn returns_none_when_all_odd() {
        assert_eq!(find_first_even(&[1, 3, 5, 7]), None);
    }

    #[test]
    fn returns_none_for_empty_slice() {
        assert_eq!(find_first_even(&[]), None);
    }

    // --- safe_increment ---

    #[test]
    fn increments_some_value() {
        assert_eq!(safe_increment(Some(41)), Some(42));
    }

    #[test]
    fn increment_of_none_is_none() {
        assert_eq!(safe_increment(None), None);
    }
}
