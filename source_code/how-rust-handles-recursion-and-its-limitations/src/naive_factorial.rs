/// Classic recursive factorial — each call pushes a new frame onto the
/// thread's fixed-size stack.  Works fine for small `n` but will blow the
/// stack once depth exceeds the OS-provided limit.
pub fn naive_factorial(n: u64) -> u64 {
    if n <= 1 {
        return 1;
    }
    n * naive_factorial(n - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factorial_of_zero() {
        assert_eq!(naive_factorial(0), 1);
    }

    #[test]
    fn factorial_of_one() {
        assert_eq!(naive_factorial(1), 1);
    }

    #[test]
    fn factorial_of_20() {
        assert_eq!(naive_factorial(20), 2_432_902_008_176_640_000);
    }

    /// Stack overflow aborts the process (not a catchable panic), so we
    /// verify it by spawning a child process and checking the exit code.
    #[test]
    fn factorial_overflows_stack_in_subprocess() {
        let exe = std::env::current_exe().unwrap();
        let output = std::process::Command::new(exe)
            .env("RUN_OVERFLOW_TEST", "naive_factorial")
            .env("RUST_MIN_STACK", "65536") // 64 KiB
            .output()
            .unwrap();
        assert!(
            !output.status.success(),
            "Expected the subprocess to abort from stack overflow"
        );
    }

    /// Entry point the subprocess test uses.  When the env var is set the
    /// test binary calls this and exits, so the main test runner is safe.
    #[test]
    fn overflow_subprocess_harness() {
        if std::env::var("RUN_OVERFLOW_TEST").as_deref() == Ok("naive_factorial") {
            naive_factorial(1_000_000);
        }
    }
}
