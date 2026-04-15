/// Tail-recursive factorial using an accumulator.
///
/// Structurally this is a tail call — the recursive invocation is the last
/// operation. However, Rust (and LLVM) do **not** guarantee tail-call
/// optimization (TCO). Whether the compiler eliminates the extra frames
/// depends on the optimization level and heuristics.
///
/// To inspect whether TCO was applied:
/// ```text
/// cargo install cargo-show-asm
/// cargo asm rust_recursion_demystified::tail_recursion::tail_recursive_factorial
/// ```
pub fn tail_recursive_factorial(n: u64) -> u64 {
    fn helper(n: u64, acc: u64) -> u64 {
        if n == 0 {
            acc
        } else {
            helper(n - 1, acc * n)
        }
    }
    helper(n, 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factorial::factorial_iterative;

    #[test]
    fn matches_iterative_version() {
        for n in 0..=20 {
            assert_eq!(
                tail_recursive_factorial(n),
                factorial_iterative(n),
                "mismatch at n = {n}"
            );
        }
    }

    #[test]
    fn known_values() {
        assert_eq!(tail_recursive_factorial(0), 1);
        assert_eq!(tail_recursive_factorial(1), 1);
        assert_eq!(tail_recursive_factorial(5), 120);
        assert_eq!(tail_recursive_factorial(20), 2_432_902_008_176_640_000);
    }
}
