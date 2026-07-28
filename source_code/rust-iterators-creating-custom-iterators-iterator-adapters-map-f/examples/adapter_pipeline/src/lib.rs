/// Represents a sensor reading with an id and raw voltage value.
#[derive(Debug, Clone, PartialEq)]
pub struct SensorReading {
    pub id: usize,
    pub label: String,
    pub voltage: f64,
}

/// Calibration offsets applied per-reading via `zip`.
pub const CALIBRATION_OFFSETS: [f64; 5] = [0.1, -0.05, 0.2, -0.1, 0.15];

/// Converts a raw voltage to a temperature in Celsius.
/// This is a simplified linear conversion for demonstration purposes.
pub fn voltage_to_celsius(v: f64) -> f64 {
    (v - 0.5) * 100.0
}

/// Runs a multi-step iterator adapter pipeline that:
/// 1. **filter** – keeps only readings above a voltage threshold
/// 2. **map** – converts voltage to calibrated temperature
/// 3. **zip** – pairs each result with a calibration offset
/// 4. **map** – applies the calibration offset
/// 5. **enumerate** – attaches a sequential index
/// 6. **take** – limits output to `limit` items
///
/// Returns a `Vec<SensorReading>` with the processed results.
pub fn process_readings(raw_voltages: &[f64], threshold: f64, limit: usize) -> Vec<SensorReading> {
    raw_voltages
        .iter()
        .filter(|&&v| v > threshold)
        .map(|&v| voltage_to_celsius(v))
        .zip(CALIBRATION_OFFSETS.iter().cycle())
        .map(|(temp, &offset)| temp + offset)
        .enumerate()
        .take(limit)
        .map(|(i, temp)| SensorReading {
            id: i,
            label: format!("sensor_{i}"),
            voltage: temp, // now holds calibrated temperature
        })
        .collect()
}

/// Demonstrates `zip` to merge two independent sequences into labeled pairs.
pub fn zip_labels_with_values(labels: &[&str], values: &[i32]) -> Vec<(String, i32)> {
    labels
        .iter()
        .zip(values.iter())
        .map(|(&label, &val)| (label.to_owned(), val))
        .collect()
}

/// Shows how `enumerate` + `filter` + `map` work together to find
/// the positions and squared values of all even numbers in a slice.
pub fn even_positions_squared(nums: &[i32]) -> Vec<(usize, i32)> {
    nums.iter()
        .enumerate()
        .filter(|(_, &n)| n % 2 == 0)
        .map(|(i, &n)| (i, n * n))
        .collect()
}

/// Chains multiple adapters to build a summary string:
/// take → filter → map → collect into a comma-separated string.
pub fn top_positive_labels(values: &[i32], take_first: usize) -> String {
    values
        .iter()
        .take(take_first)
        .filter(|&&v| v > 0)
        .enumerate()
        .map(|(i, &v)| format!("#{}: {v}", i + 1))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- voltage_to_celsius ---

    #[test]
    fn test_voltage_to_celsius_known_values() {
        assert!((voltage_to_celsius(0.5) - 0.0).abs() < f64::EPSILON);
        assert!((voltage_to_celsius(1.0) - 50.0).abs() < f64::EPSILON);
        assert!((voltage_to_celsius(1.5) - 100.0).abs() < f64::EPSILON);
    }

    // --- process_readings (the full pipeline) ---

    #[test]
    fn test_process_readings_basic() {
        let raw = vec![0.3, 0.8, 1.2, 0.4, 1.5, 0.9, 2.0];
        let results = process_readings(&raw, 0.5, 3);

        assert_eq!(results.len(), 3, "take(3) should limit to 3 items");
        assert_eq!(results[0].id, 0);
        assert_eq!(results[0].label, "sensor_0");

        // First passing value is 0.8 → celsius = 30.0, offset[0] = 0.1 → 30.1
        assert!((results[0].voltage - 30.1).abs() < 1e-9);
    }

    #[test]
    fn test_process_readings_filters_below_threshold() {
        let raw = vec![0.1, 0.2, 0.3];
        let results = process_readings(&raw, 0.5, 10);
        assert!(results.is_empty(), "all values below threshold should be filtered out");
    }

    #[test]
    fn test_process_readings_limit_exceeds_input() {
        let raw = vec![0.8, 0.9];
        let results = process_readings(&raw, 0.5, 100);
        assert_eq!(results.len(), 2, "should return only available items");
    }

    #[test]
    fn test_process_readings_empty_input() {
        let results = process_readings(&[], 0.5, 5);
        assert!(results.is_empty());
    }

    #[test]
    fn test_process_readings_sequential_ids() {
        let raw = vec![0.8, 0.9, 1.0, 1.1, 1.2];
        let results = process_readings(&raw, 0.5, 5);
        for (i, r) in results.iter().enumerate() {
            assert_eq!(r.id, i);
            assert_eq!(r.label, format!("sensor_{i}"));
        }
    }

    // --- zip_labels_with_values ---

    #[test]
    fn test_zip_labels_with_values() {
        let labels = &["alpha", "beta", "gamma"];
        let values = &[10, 20, 30];
        let result = zip_labels_with_values(labels, values);
        assert_eq!(
            result,
            vec![
                ("alpha".to_owned(), 10),
                ("beta".to_owned(), 20),
                ("gamma".to_owned(), 30),
            ]
        );
    }

    #[test]
    fn test_zip_unequal_lengths_truncates() {
        let labels = &["a", "b"];
        let values = &[1, 2, 3, 4];
        let result = zip_labels_with_values(labels, values);
        assert_eq!(result.len(), 2, "zip stops at the shorter iterator");
    }

    // --- even_positions_squared ---

    #[test]
    fn test_even_positions_squared() {
        let nums = &[1, 2, 3, 4, 5, 6];
        let result = even_positions_squared(nums);
        // Even values: 2 (idx 1), 4 (idx 3), 6 (idx 5)
        assert_eq!(result, vec![(1, 4), (3, 16), (5, 36)]);
    }

    #[test]
    fn test_even_positions_squared_no_evens() {
        let nums = &[1, 3, 5, 7];
        let result = even_positions_squared(nums);
        assert!(result.is_empty());
    }

    #[test]
    fn test_even_positions_squared_all_evens() {
        let nums = &[2, 4];
        let result = even_positions_squared(nums);
        assert_eq!(result, vec![(0, 4), (1, 16)]);
    }

    // --- top_positive_labels ---

    #[test]
    fn test_top_positive_labels() {
        let values = &[5, -3, 10, 0, 7, -1, 2];
        let result = top_positive_labels(values, 5);
        // take first 5 → [5, -3, 10, 0, 7], filter > 0 → [5, 10, 7]
        assert_eq!(result, "#1: 5, #2: 10, #3: 7");
    }

    #[test]
    fn test_top_positive_labels_none_positive() {
        let values = &[-1, -2, -3];
        let result = top_positive_labels(values, 3);
        assert_eq!(result, "");
    }

    #[test]
    fn test_top_positive_labels_take_zero() {
        let values = &[1, 2, 3];
        let result = top_positive_labels(values, 0);
        assert_eq!(result, "");
    }
}
