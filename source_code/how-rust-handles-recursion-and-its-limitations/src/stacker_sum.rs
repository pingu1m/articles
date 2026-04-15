/// Recursive sum **without** stack-growth protection.
/// Will overflow on deep inputs when the thread stack is small.
pub fn recursive_sum_unguarded(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    n + recursive_sum_unguarded(n - 1)
}

/// Same algorithm, but wrapped with `stacker::maybe_grow` so that the
/// runtime allocates extra heap-backed stack segments when remaining
/// stack drops below 32 KiB, growing 1 MiB at a time.
pub fn stacker_recursive_sum(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    stacker::maybe_grow(32 * 1024, 1024 * 1024, || {
        n + stacker_recursive_sum(n - 1)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_input() {
        assert_eq!(stacker_recursive_sum(100), 5050);
    }

    #[test]
    fn large_input_no_overflow() {
        assert_eq!(stacker_recursive_sum(1_000_000), 500_000_500_000);
    }

    /// Stack overflow aborts the process, so we verify via subprocess.
    #[test]
    fn unguarded_overflows_in_subprocess() {
        let exe = std::env::current_exe().unwrap();
        let output = std::process::Command::new(exe)
            .env("RUN_OVERFLOW_TEST", "recursive_sum")
            .env("RUST_MIN_STACK", "65536")
            .output()
            .unwrap();
        assert!(
            !output.status.success(),
            "Expected the subprocess to abort from stack overflow"
        );
    }

    #[test]
    fn overflow_subprocess_harness() {
        if std::env::var("RUN_OVERFLOW_TEST").as_deref() == Ok("recursive_sum") {
            recursive_sum_unguarded(1_000_000);
        }
    }
}
