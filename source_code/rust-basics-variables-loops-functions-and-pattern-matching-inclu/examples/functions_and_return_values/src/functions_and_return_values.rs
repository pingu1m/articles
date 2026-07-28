//! # Functions and Return Values
//!
//! This module demonstrates three idiomatic Rust function patterns:
//!
//! 1. **Implicit return** – the last expression in a function body (no
//!    semicolon) is automatically returned.
//! 2. **Explicit return** – the `return` keyword exits a function early,
//!    useful for guard clauses and branching logic.
//! 3. **Function composition** – combining small, focused functions to build
//!    richer behaviour without duplication.

use std::f64;

// ---------------------------------------------------------------------------
// 1. Implicit return — celsius to Fahrenheit conversion
// ---------------------------------------------------------------------------

/// Converts a temperature in Celsius to Fahrenheit.
///
/// The formula is:  `F = C × 9/5 + 32`
///
/// This function demonstrates **implicit return**: the last expression in the
/// body (with no trailing semicolon) is the return value.  No `return`
/// keyword is needed.
///
/// # Examples
/// ```
/// // 0 °C → 32 °F  (freezing point of water)
/// assert_eq!(celsius_to_fahrenheit(0.0), 32.0);
/// // 100 °C → 212 °F  (boiling point of water)
/// assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
/// // −40 °C = −40 °F  (the two scales meet)
/// assert_eq!(celsius_to_fahrenheit(-40.0), -40.0);
/// ```
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0 // implicit return — no semicolon, no `return`
}

// ---------------------------------------------------------------------------
// 2. Explicit return — helper using early-return guard clause
// ---------------------------------------------------------------------------

/// Returns a human-readable description of a Fahrenheit temperature.
///
/// This function demonstrates **explicit return**: the `return` keyword exits
/// the function immediately from inside an `if` branch (a guard clause).
/// The final arm uses implicit return for variety — both styles are valid and
/// can be mixed freely.
pub fn describe_temperature(fahrenheit: f64) -> &'static str {
    if fahrenheit < 32.0 {
        return "below freezing"; // early exit — explicit return
    }
    if fahrenheit == 32.0 {
        return "exactly freezing"; // early exit — explicit return
    }
    if fahrenheit >= 212.0 {
        return "boiling or above"; // early exit — explicit return
    }
    // No early return triggered — fall through to implicit return.
    "above freezing but below boiling"
}

// ---------------------------------------------------------------------------
// 3. Function composition — convert then describe
// ---------------------------------------------------------------------------

/// Converts a Celsius value and returns a combined description string.
///
/// Demonstrates **function composition**: `celsius_to_fahrenheit` and
/// `describe_temperature` are small, single-purpose functions that are
/// combined here to produce a richer result.
pub fn convert_and_describe(celsius: f64) -> String {
    let fahrenheit = celsius_to_fahrenheit(celsius); // compose step 1
    let label = describe_temperature(fahrenheit);    // compose step 2
    format!("{:.1} °C = {:.1} °F ({})", celsius, fahrenheit, label)
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    // --- celsius_to_fahrenheit() ---

    #[test]
    fn test_freezing_point_conversion() {
        // 0 °C must equal 32 °F
        assert_eq!(celsius_to_fahrenheit(0.0), 32.0);
    }

    #[test]
    fn test_boiling_point_conversion() {
        // 100 °C must equal 212 °F
        assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
    }

    #[test]
    fn test_crossover_point_conversion() {
        // −40 °C = −40 °F — the two scales are equal here
        assert_eq!(celsius_to_fahrenheit(-40.0), -40.0);
    }

    #[test]
    fn test_body_temperature_conversion() {
        // 37 °C (body temp) → 98.6 °F
        let result = celsius_to_fahrenheit(37.0);
        assert!((result - 98.6).abs() < 1e-9, "expected ~98.6, got {}", result);
    }

    // --- describe_temperature() ---

    #[test]
    fn test_describe_below_freezing() {
        assert_eq!(describe_temperature(0.0), "below freezing");
        assert_eq!(describe_temperature(-10.0), "below freezing");
    }

    #[test]
    fn test_describe_exactly_freezing() {
        assert_eq!(describe_temperature(32.0), "exactly freezing");
    }

    #[test]
    fn test_describe_above_freezing() {
        assert_eq!(
            describe_temperature(72.0),
            "above freezing but below boiling"
        );
    }

    #[test]
    fn test_describe_boiling() {
        assert_eq!(describe_temperature(212.0), "boiling or above");
        assert_eq!(describe_temperature(250.0), "boiling or above");
    }

    // --- convert_and_describe() — function composition ---

    #[test]
    fn test_convert_and_describe_freezing() {
        let result = convert_and_describe(0.0);
        assert!(result.contains("32.0"), "expected 32.0 in: {}", result);
        assert!(result.contains("exactly freezing"), "expected label in: {}", result);
    }

    #[test]
    fn test_convert_and_describe_boiling() {
        let result = convert_and_describe(100.0);
        assert!(result.contains("212.0"), "expected 212.0 in: {}", result);
        assert!(result.contains("boiling"), "expected boiling label in: {}", result);
    }
}
