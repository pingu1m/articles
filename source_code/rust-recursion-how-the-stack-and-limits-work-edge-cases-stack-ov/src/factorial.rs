/// Classic recursive factorial.
/// Each call adds a stack frame: factorial(n) → factorial(n-1) → … → factorial(0).
/// For large `n` this will overflow the stack before exceeding `u64::MAX`.
pub fn factorial_recursive(n: u64) -> u64 {
    if n == 0 {
        1
    } else {
        n * factorial_recursive(n - 1)
    }
}

/// Iterative factorial — constant stack usage regardless of `n`.
pub fn factorial_iterative(n: u64) -> u64 {
    let mut result: u64 = 1;
    for i in 2..=n {
        result *= i;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factorial_of_zero() {
        assert_eq!(factorial_recursive(0), 1);
        assert_eq!(factorial_iterative(0), 1);
    }

    #[test]
    fn factorial_of_one() {
        assert_eq!(factorial_recursive(1), 1);
        assert_eq!(factorial_iterative(1), 1);
    }

    #[test]
    fn factorial_small_values() {
        for n in 0..=20 {
            assert_eq!(
                factorial_recursive(n),
                factorial_iterative(n),
                "mismatch at n = {n}"
            );
        }
    }

    #[test]
    fn factorial_known_values() {
        assert_eq!(factorial_recursive(5), 120);
        assert_eq!(factorial_recursive(10), 3_628_800);
        assert_eq!(factorial_recursive(20), 2_432_902_008_176_640_000);
    }
}
