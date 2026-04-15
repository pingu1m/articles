/// Mutual recursion: `is_even` calls `is_odd` and vice versa.
/// Works correctly but each level costs *two* stack frames (one per function).
pub fn is_even(n: u64) -> bool {
    if n == 0 {
        true
    } else {
        is_odd(n - 1)
    }
}

pub fn is_odd(n: u64) -> bool {
    if n == 0 {
        false
    } else {
        is_even(n - 1)
    }
}

/// Iterative parity — zero stack growth regardless of input.
pub fn is_even_iterative(n: u64) -> bool {
    n % 2 == 0
}

pub fn is_odd_iterative(n: u64) -> bool {
    n % 2 == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_values() {
        for n in 0..=10 {
            assert_eq!(is_even(n), n % 2 == 0, "is_even failed at {n}");
            assert_eq!(is_odd(n), n % 2 == 1, "is_odd failed at {n}");
        }
    }

    #[test]
    fn iterative_matches_modulo() {
        for n in 0..=1_000 {
            assert_eq!(is_even_iterative(n), n % 2 == 0);
            assert_eq!(is_odd_iterative(n), n % 2 == 1);
        }
    }

    #[test]
    fn recursive_moderate_depth_with_larger_stack() {
        // Spawn a thread with a 4 MiB stack to safely test at n = 50_000.
        let handle = std::thread::Builder::new()
            .stack_size(4 * 1024 * 1024)
            .spawn(|| {
                assert!(is_even(50_000));
                assert!(!is_odd(50_000));
                assert!(!is_even(50_001));
                assert!(is_odd(50_001));
            })
            .expect("failed to spawn thread");

        handle.join().expect("thread panicked");
    }

    // NOTE: We intentionally do not test stack overflow here.
    // A stack overflow in Rust triggers a process abort (SIGABRT/SIGSEGV),
    // not a catchable panic. Testing it would kill the test harness.
    // The `stacker` crate can grow the stack on demand if you need
    // unbounded-depth recursion at runtime.
}
