/// Returns "Fizz", "Buzz", "FizzBuzz", or the number as a string.
pub fn fizzbuzz(n: u32) -> String {
    // `if`/`else` is an expression — the last arm's value is returned
    if n % 15 == 0 {
        String::from("FizzBuzz")
    } else if n % 3 == 0 {
        String::from("Fizz")
    } else if n % 5 == 0 {
        String::from("Buzz")
    } else {
        n.to_string()
    }
}

/// Demonstrates `for` loop, `loop` with `break` returning a value, and function calls.
pub fn run() {
    // `for` over an inclusive range
    for n in 1..=20 {
        print!("{} ", fizzbuzz(n));
    }
    println!();

    // `loop` + `break` can return a value
    let mut attempt = 0;
    let result = loop {
        attempt += 1;
        if attempt * attempt >= 50 {
            break attempt;
        }
    };
    println!("smallest n where n² >= 50: {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fizzbuzz_fizz() {
        assert_eq!(fizzbuzz(3), "Fizz");
    }

    #[test]
    fn test_fizzbuzz_buzz() {
        assert_eq!(fizzbuzz(5), "Buzz");
    }

    #[test]
    fn test_fizzbuzz_fizzbuzz() {
        assert_eq!(fizzbuzz(15), "FizzBuzz");
    }

    #[test]
    fn test_fizzbuzz_number() {
        assert_eq!(fizzbuzz(7), "7");
    }

    #[test]
    fn test_run_does_not_panic() {
        run();
    }
}
