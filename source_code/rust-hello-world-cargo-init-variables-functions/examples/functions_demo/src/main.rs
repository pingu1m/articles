/// Adds two integers using Rust's implicit return (last expression, no semicolon).
fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Returns `true` when `n` is evenly divisible by 2.
fn is_even(n: i32) -> bool {
    n % 2 == 0
}

/// Builds a human-readable description by combining `add` and `is_even`.
/// Demonstrates nested function calls and `format!` string interpolation.
fn describe_number(n: i32) -> String {
    let doubled = add(n, n);
    let parity = if is_even(n) { "even" } else { "odd" };
    format!("{n} is {parity} and doubled is {doubled}")
}

fn main() {
    let x = 5;
    println!("{}", describe_number(x));

    let y = -4;
    println!("{}", describe_number(y));

    let z = 0;
    println!("{}", describe_number(z));
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- add ---

    #[test]
    fn add_positive_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn add_negative_numbers() {
        assert_eq!(add(-2, -3), -5);
    }

    #[test]
    fn add_mixed_signs() {
        assert_eq!(add(-2, 3), 1);
    }

    #[test]
    fn add_with_zero() {
        assert_eq!(add(0, 5), 5);
        assert_eq!(add(5, 0), 5);
    }

    #[test]
    fn add_boundary_values() {
        assert_eq!(add(i32::MAX, 0), i32::MAX);
        assert_eq!(add(i32::MIN, 0), i32::MIN);
    }

    // --- is_even ---

    #[test]
    fn is_even_with_even_number() {
        assert!(is_even(4));
    }

    #[test]
    fn is_even_with_odd_number() {
        assert!(!is_even(3));
    }

    #[test]
    fn is_even_with_zero() {
        assert!(is_even(0));
    }

    #[test]
    fn is_even_with_negative_even() {
        assert!(is_even(-6));
    }

    #[test]
    fn is_even_with_negative_odd() {
        assert!(!is_even(-7));
    }

    // --- describe_number ---

    #[test]
    fn describe_positive_odd() {
        assert_eq!(describe_number(5), "5 is odd and doubled is 10");
    }

    #[test]
    fn describe_positive_even() {
        assert_eq!(describe_number(4), "4 is even and doubled is 8");
    }

    #[test]
    fn describe_zero() {
        assert_eq!(describe_number(0), "0 is even and doubled is 0");
    }

    #[test]
    fn describe_negative_odd() {
        assert_eq!(describe_number(-3), "-3 is odd and doubled is -6");
    }

    #[test]
    fn describe_negative_even() {
        assert_eq!(describe_number(-4), "-4 is even and doubled is -8");
    }
}
