/// An enum whose variants carry different data — Rust's answer to
/// "tagged unions" found in C or TypeScript discriminated unions.
enum Temperature {
    Celsius(f64),
    Fahrenheit(f64),
    Kelvin(f64),
}

impl Temperature {
    /// Convert any variant to its Celsius equivalent.
    fn to_celsius(&self) -> f64 {
        match self {
            Temperature::Celsius(c) => *c,
            Temperature::Fahrenheit(f) => (f - 32.0) * 5.0 / 9.0,
            Temperature::Kelvin(k) => k - 273.15,
        }
    }
}

/// A plain struct grouping related fields — similar to a class with
/// public properties but no inheritance.
struct WeatherReport {
    city: String,
    temperature: Temperature,
    wind_kmh: f64,
}

impl WeatherReport {
    /// Build a human-readable summary using pattern matching.
    fn summary(&self) -> String {
        let celsius = self.temperature.to_celsius();

        // `match` must cover every arm — the compiler enforces exhaustiveness.
        let description = match celsius {
            c if c < 0.0 => "freezing",
            c if c < 15.0 => "cold",
            c if c < 25.0 => "pleasant",
            c if c < 35.0 => "warm",
            _ => "scorching",
        };

        format!(
            "{}: {:.1}°C — {} (wind {:.0} km/h)",
            self.city, celsius, description, self.wind_kmh
        )
    }
}

fn main() {
    let reports = vec![
        WeatherReport {
            city: String::from("Helsinki"),
            temperature: Temperature::Celsius(-5.0),
            wind_kmh: 20.0,
        },
        WeatherReport {
            city: String::from("New York"),
            temperature: Temperature::Fahrenheit(72.0),
            wind_kmh: 12.0,
        },
        WeatherReport {
            city: String::from("Moon Base Alpha"),
            temperature: Temperature::Kelvin(40.0),
            wind_kmh: 0.0,
        },
    ];

    for report in &reports {
        println!("{}", report.summary());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- Temperature conversion tests ---

    #[test]
    fn celsius_identity() {
        let t = Temperature::Celsius(100.0);
        assert!((t.to_celsius() - 100.0).abs() < f64::EPSILON);
    }

    #[test]
    fn fahrenheit_to_celsius_freezing() {
        let t = Temperature::Fahrenheit(32.0);
        assert!((t.to_celsius() - 0.0).abs() < 1e-9);
    }

    #[test]
    fn fahrenheit_to_celsius_boiling() {
        let t = Temperature::Fahrenheit(212.0);
        assert!((t.to_celsius() - 100.0).abs() < 1e-9);
    }

    #[test]
    fn kelvin_to_celsius_absolute_zero() {
        let t = Temperature::Kelvin(0.0);
        assert!((t.to_celsius() - (-273.15)).abs() < 1e-9);
    }

    #[test]
    fn kelvin_to_celsius_boiling() {
        let t = Temperature::Kelvin(373.15);
        assert!((t.to_celsius() - 100.0).abs() < 1e-9);
    }

    // --- WeatherReport summary tests ---

    #[test]
    fn summary_freezing() {
        let r = WeatherReport {
            city: String::from("Oulu"),
            temperature: Temperature::Celsius(-10.0),
            wind_kmh: 15.0,
        };
        assert_eq!(r.summary(), "Oulu: -10.0°C — freezing (wind 15 km/h)");
    }

    #[test]
    fn summary_pleasant_from_fahrenheit() {
        let r = WeatherReport {
            city: String::from("Portland"),
            temperature: Temperature::Fahrenheit(68.0),
            wind_kmh: 8.0,
        };
        assert_eq!(r.summary(), "Portland: 20.0°C — pleasant (wind 8 km/h)");
    }

    #[test]
    fn summary_scorching() {
        let r = WeatherReport {
            city: String::from("Phoenix"),
            temperature: Temperature::Celsius(42.0),
            wind_kmh: 5.0,
        };
        assert_eq!(r.summary(), "Phoenix: 42.0°C — scorching (wind 5 km/h)");
    }

    #[test]
    fn summary_cold_from_kelvin() {
        // 283.15 K = 10°C → "cold"
        let r = WeatherReport {
            city: String::from("Lab"),
            temperature: Temperature::Kelvin(283.15),
            wind_kmh: 0.0,
        };
        assert_eq!(r.summary(), "Lab: 10.0°C — cold (wind 0 km/h)");
    }
}
