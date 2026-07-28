/// Aggregate statistics computed in a single pass over a dataset.
///
/// This example demonstrates how `Iterator::fold` can accumulate multiple
/// values at once — here we track count, sum, min, and max — without
/// requiring separate passes through the data.
#[derive(Debug, Clone, PartialEq)]
struct Stats {
    count: usize,
    sum: f64,
    min: f64,
    max: f64,
}

impl Stats {
    /// Returns a "seed" value suitable for starting a fold.
    ///
    /// `min` starts at positive infinity so that any real value is smaller,
    /// and `max` starts at negative infinity for the symmetric reason.
    fn identity() -> Self {
        Self {
            count: 0,
            sum: 0.0,
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
        }
    }

    /// Incorporates a single value into the running statistics.
    fn accumulate(mut self, value: &f64) -> Self {
        self.count += 1;
        self.sum += value;
        if *value < self.min {
            self.min = *value;
        }
        if *value > self.max {
            self.max = *value;
        }
        self
    }
}

/// Computes [`Stats`] for a slice of `f64` values in a single pass using `fold`.
///
/// The key insight is that `fold` carries an *accumulator* (here, `Stats`)
/// through every element, letting us update all four fields at once.
fn compute_stats(data: &[f64]) -> Stats {
    data.iter().fold(Stats::identity(), Stats::accumulate)
}

fn main() {
    let temperatures = [23.1, 18.4, 25.7, 19.0, 22.3, 27.8, 15.6];

    let stats = compute_stats(&temperatures);

    println!("Dataset: {:?}", temperatures);
    println!("Count : {}", stats.count);
    println!("Sum   : {:.2}", stats.sum);
    println!("Min   : {:.2}", stats.min);
    println!("Max   : {:.2}", stats.max);
    println!("Mean  : {:.2}", stats.sum / stats.count as f64);
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_of_known_dataset() {
        let data = [3.0, 1.0, 4.0, 1.5, 9.0, 2.6];
        let stats = compute_stats(&data);

        assert_eq!(stats.count, 6);
        // Compare floating-point sums with a small epsilon.
        assert!((stats.sum - 21.1).abs() < 1e-10, "sum was {}", stats.sum);
        assert!((stats.min - 1.0).abs() < 1e-10, "min was {}", stats.min);
        assert!((stats.max - 9.0).abs() < 1e-10, "max was {}", stats.max);
    }

    #[test]
    fn stats_of_single_element() {
        let data = [42.0];
        let stats = compute_stats(&data);

        assert_eq!(stats.count, 1);
        assert!((stats.sum - 42.0).abs() < 1e-10);
        assert!((stats.min - 42.0).abs() < 1e-10);
        assert!((stats.max - 42.0).abs() < 1e-10);
    }

    #[test]
    fn stats_of_empty_slice() {
        let data: [f64; 0] = [];
        let stats = compute_stats(&data);

        assert_eq!(stats.count, 0);
        assert!((stats.sum - 0.0).abs() < 1e-10);
        // min/max retain their sentinel values for an empty dataset.
        assert!(stats.min == f64::INFINITY);
        assert!(stats.max == f64::NEG_INFINITY);
    }

    #[test]
    fn stats_with_negative_values() {
        let data = [-5.0, -1.0, -3.0];
        let stats = compute_stats(&data);

        assert_eq!(stats.count, 3);
        assert!((stats.sum - (-9.0)).abs() < 1e-10);
        assert!((stats.min - (-5.0)).abs() < 1e-10);
        assert!((stats.max - (-1.0)).abs() < 1e-10);
    }
}
