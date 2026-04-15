use num_bigint::BigUint;
use num_traits::One;

/// The core trampoline building block.  A computation either needs
/// another step (`Call`) or has finished (`Done`).
pub enum Bounce<T> {
    Call(Box<dyn FnOnce() -> Bounce<T>>),
    Done(T),
}

/// Drives a trampolined computation to completion — no recursion,
/// constant stack usage regardless of how many `Call` steps there are.
pub fn run_trampoline<T>(mut bounce: Bounce<T>) -> T {
    loop {
        match bounce {
            Bounce::Done(val) => return val,
            Bounce::Call(thunk) => bounce = thunk(),
        }
    }
}

/// Factorial via trampoline — each "recursive" step returns a `Bounce`
/// instead of actually calling itself, so the stack never grows.
pub fn trampoline_factorial(n: u64) -> BigUint {
    fn step(n: u64, acc: BigUint) -> Bounce<BigUint> {
        if n <= 1 {
            Bounce::Done(acc)
        } else {
            Bounce::Call(Box::new(move || step(n - 1, acc * n)))
        }
    }
    run_trampoline(step(n, BigUint::one()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factorial_of_0() {
        assert_eq!(trampoline_factorial(0), BigUint::one());
    }

    #[test]
    fn factorial_of_20() {
        let expected: BigUint = 2_432_902_008_176_640_000u64.into();
        assert_eq!(trampoline_factorial(20), expected);
    }

    #[test]
    fn factorial_large_depth_no_overflow() {
        // 100_000 recursive steps would blow the stack naively,
        // but the trampoline keeps stack usage constant.
        let result = trampoline_factorial(100_000);
        assert!(result > BigUint::one());
    }
}
