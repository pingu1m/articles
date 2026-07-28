/// Demonstrates chaining iterator adapters (`filter` and `map`) on a `Vec<i64>`
/// of HTTP response times, then collecting the results into a new `Vec<f64>`.
///
/// Some response times are negative, which we treat as error sentinels
/// (e.g., -1 means "timeout"). The adapter chain:
///   1. `.iter()`   – creates an iterator over references to the original vec.
///   2. `.filter()` – keeps only the valid (non-negative) response times.
///   3. `.map()`    – converts each remaining value from milliseconds (`i64`)
///                    to seconds (`f64`).
///   4. `.collect()` – the *consumer* that drives the whole chain and
///                     materializes the results into a `Vec<f64>`.

/// Returns `true` when a response time is valid (non-negative).
fn is_valid(ms: &&i64) -> bool {
    // Negative values are error sentinels; discard them.
    **ms >= 0
}

/// Converts a response time from milliseconds to seconds.
fn ms_to_seconds(ms: &i64) -> f64 {
    *ms as f64 / 1000.0
}

/// Filters out error-sentinel response times and converts the rest to seconds.
///
/// This is the core example: a single expression that chains `filter`, `map`,
/// and `collect` — three of the most common iterator building blocks.
fn valid_response_times_in_seconds(times_ms: &[i64]) -> Vec<f64> {
    times_ms
        .iter() // Iterator<Item = &i64>
        .filter(is_valid) // skip negatives
        .map(ms_to_seconds) // i64 ms ➜ f64 seconds
        .collect() // drive the chain, produce Vec<f64>
}

fn main() {
    // Raw response times in milliseconds.
    // -1 represents a timeout, -2 a connection-refused error.
    let response_times_ms: Vec<i64> = vec![120, -1, 250, 480, -2, 310, 95];

    println!("Raw response times (ms): {:?}", response_times_ms);

    let seconds = valid_response_times_in_seconds(&response_times_ms);

    println!("Valid response times (seconds):");
    for (i, s) in seconds.iter().enumerate() {
        println!("  [{i}] {s:.3} s");
    }
    // Expected output:
    //   [0] 0.120 s
    //   [1] 0.250 s
    //   [2] 0.480 s
    //   [3] 0.310 s
    //   [4] 0.095 s
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    /// Helper: asserts two `f64` slices are equal within a small epsilon.
    fn assert_approx_eq(actual: &[f64], expected: &[f64], epsilon: f64) {
        assert_eq!(
            actual.len(),
            expected.len(),
            "length mismatch: got {} elements, expected {}",
            actual.len(),
            expected.len(),
        );
        for (i, (a, e)) in actual.iter().zip(expected).enumerate() {
            assert!(
                (a - e).abs() < epsilon,
                "element [{i}]: {a} ≠ {e} (epsilon = {epsilon})",
            );
        }
    }

    #[test]
    fn filters_negatives_and_converts_to_seconds() {
        let input: Vec<i64> = vec![120, -1, 250, 480, -2, 310, 95];
        let result = valid_response_times_in_seconds(&input);
        let expected: Vec<f64> = vec![0.120, 0.250, 0.480, 0.310, 0.095];

        assert_approx_eq(&result, &expected, 1e-9);
    }

    #[test]
    fn all_negative_yields_empty() {
        let input: Vec<i64> = vec![-1, -2, -99];
        let result = valid_response_times_in_seconds(&input);
        assert!(result.is_empty(), "expected empty vec for all-negative input");
    }

    #[test]
    fn empty_input_yields_empty() {
        let result = valid_response_times_in_seconds(&[]);
        assert!(result.is_empty());
    }

    #[test]
    fn zero_is_valid() {
        // 0 ms is a legitimate (if suspiciously fast) response time.
        let result = valid_response_times_in_seconds(&[0]);
        assert_approx_eq(&result, &[0.0], 1e-9);
    }
}
