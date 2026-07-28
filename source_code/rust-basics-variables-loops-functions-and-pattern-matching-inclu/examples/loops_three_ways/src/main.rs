//! # Loops Three Ways
//!
//! Rust provides three distinct loop constructs, each suited to different needs:
//!
//! | Construct | Best for |
//! |-----------|----------|
//! | `loop`    | Infinite loops that exit via `break`; can return a value. |
//! | `while`   | Condition-driven loops where the exit test is known upfront. |
//! | `for`     | Iterating over ranges, slices, or any `IntoIterator`. |
//!
//! This crate demonstrates all three with self-contained functions and a `main`
//! that calls each one and prints the results.

// ---------------------------------------------------------------------------
// 1. loop + break  — search for the first even number in a slice
// ---------------------------------------------------------------------------

/// Searches `values` for the first even number using an index-based `loop`.
///
/// Returns `Some(n)` with the first even value found, or `None` if the slice
/// contains no even numbers.
///
/// # Why `loop` here?
/// We use `loop` (rather than `while` or `for`) to demonstrate that Rust's
/// `loop` expression can produce a value by passing it to `break`:
/// `break Some(v)` exits the loop *and* makes that value the result of the
/// whole `loop { … }` expression.
fn find_first_even(values: &[u32]) -> Option<u32> {
    let mut i = 0;

    // `loop` with a break-value: the entire expression evaluates to whatever
    // is passed to `break`, so we can bind the result directly.
    loop {
        // Exit condition: we've exhausted the slice without finding an even number.
        if i >= values.len() {
            break None; // break with None — no even number found
        }

        let v = values[i];
        if v % 2 == 0 {
            break Some(v); // break with a value — found it!
        }

        i += 1;
    }
}

// ---------------------------------------------------------------------------
// 2. while — count down from `from` to 1, collecting values into a Vec
// ---------------------------------------------------------------------------

/// Counts down from `from` to `1` (inclusive) and returns all values.
///
/// # Why `while` here?
/// The exit condition (`counter > 0`) is known before we enter the loop body,
/// which makes `while` the most readable choice.
fn count_down(from: u32) -> Vec<u32> {
    let mut counter = from;
    let mut result = Vec::new();

    while counter > 0 {
        result.push(counter);
        counter -= 1; // decrement each iteration
    }

    result
}

// ---------------------------------------------------------------------------
// 3a. for over a range — sum all integers in [start, end_exclusive)
// ---------------------------------------------------------------------------

/// Returns the sum of every integer in the half-open range `[start, end_exclusive)`.
///
/// # Why `for` over a range?
/// When the number of iterations is determined by a numeric range, `for n in
/// start..end` is idiomatic and avoids manual index management.
fn sum_range(start: u32, end_exclusive: u32) -> u32 {
    let mut total = 0u32;

    for n in start..end_exclusive {
        total += n;
    }

    total
}

// ---------------------------------------------------------------------------
// 3b. for over a Vec — sum elements of a collection
// ---------------------------------------------------------------------------

/// Returns the sum of all elements in `numbers`.
///
/// # Why `for` over `.iter()`?
/// Iterating over a collection with `for item in collection.iter()` is the
/// idiomatic way to visit every element without consuming the vector.
fn sum_vec(numbers: &[u32]) -> u32 {
    let mut total = 0u32;

    for &n in numbers.iter() {
        total += n;
    }

    total
}

// ---------------------------------------------------------------------------
// main — wire everything together and print results
// ---------------------------------------------------------------------------

fn main() {
    // --- 1. loop + break ----------------------------------------------------
    let odds  = [1u32, 3, 5, 7, 8, 9]; // first even is 8
    let evens = [2u32, 4, 6];           // first even is 2
    let nones: [u32; 3] = [1, 3, 5];   // no even number

    println!("=== loop + break ===");
    println!(
        "find_first_even({odds:?}) = {:?}",
        find_first_even(&odds)   // Some(8)
    );
    println!(
        "find_first_even({evens:?}) = {:?}",
        find_first_even(&evens)  // Some(2)
    );
    println!(
        "find_first_even({nones:?}) = {:?}",
        find_first_even(&nones)  // None
    );

    // --- 2. while -----------------------------------------------------------
    println!("\n=== while ===");
    let countdown = count_down(5);
    println!("count_down(5) = {countdown:?}"); // [5, 4, 3, 2, 1]

    // --- 3a. for over range -------------------------------------------------
    println!("\n=== for over range ===");
    let total = sum_range(1, 6); // 1+2+3+4+5 = 15
    println!("sum_range(1, 6) = {total}");

    // --- 3b. for over Vec ---------------------------------------------------
    println!("\n=== for over Vec ===");
    let numbers = vec![10u32, 20, 30, 40];
    let vec_sum = sum_vec(&numbers);
    println!("sum_vec({numbers:?}) = {vec_sum}"); // 100
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    // --- find_first_even() — loop + break -----------------------------------

    #[test]
    fn test_find_first_even_returns_first_match() {
        // 8 is the first even number even though smaller odds precede it.
        assert_eq!(find_first_even(&[1, 3, 5, 7, 8, 9]), Some(8));
    }

    #[test]
    fn test_find_first_even_at_start() {
        // 2 is at index 0 — the very first element.
        assert_eq!(find_first_even(&[2, 4, 6]), Some(2));
    }

    #[test]
    fn test_find_first_even_returns_none_for_all_odds() {
        // No even number in the slice → None.
        assert_eq!(find_first_even(&[1, 3, 5]), None);
    }

    #[test]
    fn test_find_first_even_empty_slice_returns_none() {
        assert_eq!(find_first_even(&[]), None);
    }

    // --- count_down() — while -----------------------------------------------

    #[test]
    fn test_count_down_produces_correct_sequence() {
        assert_eq!(count_down(5), vec![5, 4, 3, 2, 1]);
    }

    #[test]
    fn test_count_down_from_one_produces_single_element() {
        assert_eq!(count_down(1), vec![1]);
    }

    #[test]
    fn test_count_down_from_zero_produces_empty_vec() {
        assert_eq!(count_down(0), Vec::<u32>::new());
    }

    // --- sum_range() — for over range ---------------------------------------

    #[test]
    fn test_sum_range_one_to_five() {
        // 1 + 2 + 3 + 4 + 5 = 15
        assert_eq!(sum_range(1, 6), 15);
    }

    #[test]
    fn test_sum_range_empty_range_returns_zero() {
        // start == end_exclusive → empty range
        assert_eq!(sum_range(5, 5), 0);
    }

    #[test]
    fn test_sum_range_single_element() {
        assert_eq!(sum_range(7, 8), 7);
    }

    // --- sum_vec() — for over Vec -------------------------------------------

    #[test]
    fn test_sum_vec_basic() {
        assert_eq!(sum_vec(&[10, 20, 30, 40]), 100);
    }

    #[test]
    fn test_sum_vec_empty_slice_returns_zero() {
        assert_eq!(sum_vec(&[]), 0);
    }
}
