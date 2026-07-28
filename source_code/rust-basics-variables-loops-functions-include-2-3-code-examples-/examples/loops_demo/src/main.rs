//! # Loops Demo
//!
//! Demonstrates three loop constructs available in Rust:
//!
//! 1. **`loop` / `break`** — an infinite loop that returns a value via `break`.
//! 2. **`while`** — condition-controlled loop (classic countdown pattern).
//! 3. **`for` + `enumerate`** — iterating over a slice with an index.

fn main() {
    // -------------------------------------------------------------------------
    // 1. loop / break returning a value
    // -------------------------------------------------------------------------
    let numbers = [3, 7, 2, 8, 5, 4];
    let first_even = find_first_even(&numbers);
    println!("First even number: {first_even}");

    // -------------------------------------------------------------------------
    // 2. while countdown
    // -------------------------------------------------------------------------
    println!("Countdown:");
    countdown(3);

    // -------------------------------------------------------------------------
    // 3. for with enumerate over a slice
    // -------------------------------------------------------------------------
    let fruits = ["apple", "banana", "cherry"];
    println!("Fruit list:");
    print_indexed(&fruits);
}

// =============================================================================
// Loop functions
// =============================================================================

/// Scan `nums` left-to-right and return the first even element.
///
/// Uses a `loop` + `break`-with-value to demonstrate how Rust allows a loop
/// to produce a result directly.  Panics if no even number is found (kept
/// simple for the educational example; production code would return `Option`).
pub fn find_first_even(nums: &[i32]) -> i32 {
    let mut index = 0;

    // `loop` creates an unconditional loop.  The value after `break` becomes
    // the value of the entire `loop` expression.
    let result = loop {
        if index >= nums.len() {
            panic!("no even number found in slice");
        }

        if nums[index] % 2 == 0 {
            break nums[index]; // ← the loop expression evaluates to this value
        }

        index += 1;
    };

    result
}

/// Count down from `from` to 1, printing each number, then print "Go!".
///
/// Uses a `while` loop — the idiomatic choice when the number of iterations
/// depends on a condition evaluated before each iteration.
pub fn countdown(from: u32) {
    let mut count = from;

    while count > 0 {
        println!("  {count}...");
        count -= 1; // decrement; loop exits when count reaches 0
    }

    println!("  Go!");
}

/// Print each item in `items` with its 0-based index.
///
/// `for … in iter.enumerate()` is the idiomatic way to iterate and track an
/// index simultaneously — no manual counter variable required.
pub fn print_indexed(items: &[&str]) {
    for (index, item) in items.iter().enumerate() {
        println!("  [{index}] {item}");
    }
}

// =============================================================================
// Tests
// =============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    // --- find_first_even --------------------------------------------------------

    #[test]
    fn first_even_found_at_start() {
        assert_eq!(find_first_even(&[2, 3, 5]), 2);
    }

    #[test]
    fn first_even_found_in_middle() {
        assert_eq!(find_first_even(&[3, 7, 4, 9]), 4);
    }

    #[test]
    fn first_even_found_at_end() {
        assert_eq!(find_first_even(&[1, 3, 5, 8]), 8);
    }

    #[test]
    #[should_panic(expected = "no even number found")]
    fn first_even_panics_when_none() {
        find_first_even(&[1, 3, 5]);
    }

    // --- countdown --------------------------------------------------------------
    // countdown() only produces side-effects (println!), so we verify it runs
    // without panicking for a representative range of inputs.

    #[test]
    fn countdown_from_zero_does_not_panic() {
        countdown(0); // while-condition is immediately false; "Go!" is printed
    }

    #[test]
    fn countdown_from_five_does_not_panic() {
        countdown(5);
    }

    // --- print_indexed ----------------------------------------------------------
    // print_indexed() only produces side-effects, so we verify it runs without
    // panicking for empty and non-empty slices.

    #[test]
    fn print_indexed_empty_slice() {
        print_indexed(&[]);
    }

    #[test]
    fn print_indexed_non_empty_slice() {
        print_indexed(&["a", "b", "c"]);
    }
}
