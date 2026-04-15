/// Fibonacci in tail-recursive style using an accumulator pair.
///
/// Rust/LLVM *may* optimise this into a loop in release mode, but there is
/// **no language-level guarantee** of tail-call elimination.
/// `#[inline(never)]` keeps the function visible in disassembly so you can
/// verify whether LLVM actually applied TCO.
#[inline(never)]
pub fn tail_recursive_fib(n: u64) -> u64 {
    fn inner(n: u64, a: u64, b: u64) -> u64 {
        if n == 0 {
            return a;
        }
        inner(n - 1, b, a + b)
    }
    inner(n, 0, 1)
}

/// Iterative version for comparison — guaranteed O(1) stack usage.
pub fn iterative_fib(n: u64) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        let tmp = a + b;
        a = b;
        b = tmp;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fib_base_cases() {
        assert_eq!(tail_recursive_fib(0), 0);
        assert_eq!(tail_recursive_fib(1), 1);
    }

    #[test]
    fn fib_10() {
        assert_eq!(tail_recursive_fib(10), 55);
    }

    #[test]
    fn fib_40() {
        assert_eq!(tail_recursive_fib(40), 102334155);
    }

    #[test]
    fn tail_matches_iterative() {
        for n in 0..50 {
            assert_eq!(
                tail_recursive_fib(n),
                iterative_fib(n),
                "mismatch at n = {n}"
            );
        }
    }
}
