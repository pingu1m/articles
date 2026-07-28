/// Pure arithmetic: returns the square of a number.
fn square(n: i32) -> i32 {
    n * n // expression-based return — no semicolon, no `return` keyword needed
}

/// Checks whether a year is a leap year according to the Gregorian calendar.
fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

/// Builds a friendly greeting string using `format!`.
fn greet(name: &str, language: &str) -> String {
    format!("Hello, {name}! Welcome to {language}.")
}

fn main() {
    let value = 7;
    println!("The square of {value} is {}", square(value));

    let year = 2024;
    println!("{year} is a leap year: {}", is_leap_year(year));

    let message = greet("Alice", "Rust");
    println!("{message}");
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- square ---

    #[test]
    fn square_positive() {
        assert_eq!(square(5), 25);
    }

    #[test]
    fn square_zero() {
        assert_eq!(square(0), 0);
    }

    #[test]
    fn square_negative() {
        assert_eq!(square(-3), 9);
    }

    // --- is_leap_year ---

    #[test]
    fn leap_year_divisible_by_4() {
        assert!(is_leap_year(2024));
    }

    #[test]
    fn not_leap_year_divisible_by_100() {
        assert!(!is_leap_year(1900));
    }

    #[test]
    fn leap_year_divisible_by_400() {
        assert!(is_leap_year(2000));
    }

    #[test]
    fn not_leap_year_odd() {
        assert!(!is_leap_year(2023));
    }

    // --- greet ---

    #[test]
    fn greet_contains_name_and_language() {
        let result = greet("Bob", "Rust");
        assert_eq!(result, "Hello, Bob! Welcome to Rust.");
    }

    #[test]
    fn greet_different_inputs() {
        let result = greet("Eve", "Python");
        assert_eq!(result, "Hello, Eve! Welcome to Python.");
    }
}
