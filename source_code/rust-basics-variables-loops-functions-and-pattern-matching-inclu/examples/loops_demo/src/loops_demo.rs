//! # Loops Demo
//!
//! Demonstrates the four loop constructs in Rust:
//!
//! | Construct        | Use-case                                         |
//! |------------------|--------------------------------------------------|
//! | `loop`           | Infinite loop; `break <value>` returns a value   |
//! | `while <cond>`   | Repeat while a condition is true                 |
//! | `for x in iter`  | Iterate over a range or any `IntoIterator`       |
//! | labeled `'label: loop { … break 'label; }` | Exit an outer loop from an inner one |

/// Uses an infinite `loop` that breaks once a counter exceeds `threshold`,
/// returning the final counter value.
///
/// This pattern is useful when the number of iterations is not known upfront
/// and the exit condition can only be checked *inside* the loop body.
pub fn loop_break_value(threshold: u32) -> u32 {
    let mut counter = 0;

    // `loop` runs forever until a `break` is hit.
    // The value placed after `break` becomes the value of the whole
    // `loop { … }` expression.
    let result = loop {
        counter += 1;

        if counter >= threshold {
            // Break out of the loop *and* return `counter` as the result.
            break counter;
        }
    };

    result
}

/// Uses a `while` loop to count down from `start` to 0.
///
/// Returns how many iterations the loop executed (equal to `start + 1`
/// because the final iteration checks 0 and then the condition becomes false).
pub fn while_countdown(start: u32) -> u32 {
    let mut number = start;
    let mut steps = 0u32;

    // The loop body runs as long as `number != 0`.
    while number != 0 {
        println!("  {}!", number);
        number -= 1;
        steps += 1;
    }
    println!("  LIFTOFF!!");

    steps
}

/// Sums all integers from `low` to `high` (inclusive) using a `for` range.
///
/// `low..=high` is an *inclusive* range; `low..high` would exclude `high`.
pub fn for_range_sum(low: u32, high: u32) -> u32 {
    let mut sum = 0u32;

    // `for x in low..=high` iterates x = low, low+1, …, high.
    for n in low..=high {
        sum += n;
    }

    sum
}

/// Multiplies all elements in a slice together using a `for`-over-iterator.
///
/// Slices implement `IntoIterator`, so we can iterate them directly.
/// The `.iter()` call yields shared references (`&u32`), which we dereference
/// with `*n`.
pub fn for_iterator_product(values: &[u32]) -> u32 {
    let mut product = 1u32;

    for &n in values.iter() {
        product *= n;
    }

    product
}

/// Searches a conceptual grid for the first cell where `row * col == target`.
///
/// Demonstrates a **labeled loop**: the outer loop is tagged `'outer` so that
/// `break 'outer` from inside the inner loop exits *both* loops at once —
/// without this, a plain `break` would only exit the inner loop.
///
/// Returns `(row, col)` of the matching cell, or `(0, 0)` if not found within
/// the searched range.
pub fn labeled_nested_loop(target: u32) -> (u32, u32) {
    let mut found = (0u32, 0u32);

    'outer: for row in 1..=target {
        for col in 1..=target {
            if row * col == target {
                found = (row, col);
                // Break the *outer* loop — we are done searching.
                break 'outer;
            }
        }
    }

    found
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    // --- loop_break_value ---

    #[test]
    fn loop_returns_value_at_threshold() {
        // counter starts at 0 and increments before the check, so it hits
        // 10 on the 10th iteration.
        assert_eq!(loop_break_value(10), 10);
    }

    #[test]
    fn loop_returns_one_for_threshold_one() {
        assert_eq!(loop_break_value(1), 1);
    }

    // --- while_countdown ---

    #[test]
    fn while_countdown_counts_correct_steps() {
        // Counting from 5 down to 1 is 5 iterations.
        assert_eq!(while_countdown(5), 5);
    }

    #[test]
    fn while_countdown_zero_start_is_zero_steps() {
        assert_eq!(while_countdown(0), 0);
    }

    // --- for_range_sum ---

    #[test]
    fn range_sum_one_to_ten() {
        // 1+2+…+10 = 55
        assert_eq!(for_range_sum(1, 10), 55);
    }

    #[test]
    fn range_sum_one_to_hundred_gauss() {
        // Gauss formula: n*(n+1)/2 = 100*101/2 = 5050
        assert_eq!(for_range_sum(1, 100), 5_050);
    }

    #[test]
    fn range_sum_single_element() {
        assert_eq!(for_range_sum(7, 7), 7);
    }

    // --- for_iterator_product ---

    #[test]
    fn iterator_product_factorial_5() {
        // 1 × 2 × 3 × 4 × 5 = 120
        assert_eq!(for_iterator_product(&[1, 2, 3, 4, 5]), 120);
    }

    #[test]
    fn iterator_product_single_element() {
        assert_eq!(for_iterator_product(&[42]), 42);
    }

    #[test]
    fn iterator_product_empty_slice_is_one() {
        // The multiplicative identity is 1 (neutral element).
        assert_eq!(for_iterator_product(&[]), 1);
    }

    // --- labeled_nested_loop ---

    #[test]
    fn labeled_loop_finds_factor_pair() {
        // 1 × 5 == 5 — first pair found in row-major order.
        assert_eq!(labeled_nested_loop(5), (1, 5));
    }

    #[test]
    fn labeled_loop_finds_first_pair_for_four() {
        // 1 × 4 == 4 — first pair found.
        assert_eq!(labeled_nested_loop(4), (1, 4));
    }

    #[test]
    fn labeled_loop_finds_first_pair_for_six() {
        // 1 × 6 == 6 — first pair found (target=6, range 1..=6).
        assert_eq!(labeled_nested_loop(6), (1, 6));
    }
}
