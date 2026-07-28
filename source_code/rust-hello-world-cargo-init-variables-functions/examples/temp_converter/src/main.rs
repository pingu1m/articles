/// Represents the direction of a temperature conversion.
enum Scale {
    CelsiusToFahrenheit,
    FahrenheitToCelsius,
}

/// Converts a temperature `value` according to the given `scale`.
///
/// Uses the standard formulas:
/// - C → F: value × 9/5 + 32
/// - F → C: (value − 32) × 5/9
fn convert(value: f64, scale: Scale) -> f64 {
    match scale {
        Scale::CelsiusToFahrenheit => value * 9.0 / 5.0 + 32.0,
        Scale::FahrenheitToCelsius => (value - 32.0) * 5.0 / 9.0,
    }
}

fn main() {
    let boiling_c: f64 = 100.0;
    let boiling_f = convert(boiling_c, Scale::CelsiusToFahrenheit);
    println!("{boiling_c} °C = {boiling_f} °F");

    let freezing_f: f64 = 32.0;
    let freezing_c = convert(freezing_f, Scale::FahrenheitToCelsius);
    println!("{freezing_f} °F = {freezing_c} °C");

    let body_c: f64 = 37.0;
    let body_f = convert(body_c, Scale::CelsiusToFahrenheit);
    println!("{body_c} °C = {body_f:.1} °F");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f64 = 1e-9;

    #[test]
    fn boiling_point_c_to_f() {
        let result = convert(100.0, Scale::CelsiusToFahrenheit);
        assert!((result - 212.0).abs() < EPSILON, "expected 212.0, got {result}");
    }

    #[test]
    fn freezing_point_f_to_c() {
        let result = convert(32.0, Scale::FahrenheitToCelsius);
        assert!((result - 0.0).abs() < EPSILON, "expected 0.0, got {result}");
    }

    #[test]
    fn round_trip_celsius() {
        let original = 37.0_f64;
        let round_tripped = convert(
            convert(original, Scale::CelsiusToFahrenheit),
            Scale::FahrenheitToCelsius,
        );
        assert!(
            (round_tripped - original).abs() < EPSILON,
            "round-trip failed: expected {original}, got {round_tripped}"
        );
    }

    #[test]
    fn round_trip_fahrenheit() {
        let original = 98.6_f64;
        let round_tripped = convert(
            convert(original, Scale::FahrenheitToCelsius),
            Scale::CelsiusToFahrenheit,
        );
        assert!(
            (round_tripped - original).abs() < EPSILON,
            "round-trip failed: expected {original}, got {round_tripped}"
        );
    }

    #[test]
    fn absolute_zero() {
        let result = convert(-273.15, Scale::CelsiusToFahrenheit);
        assert!((result - (-459.67)).abs() < 1e-6, "expected -459.67, got {result}");
    }
}
