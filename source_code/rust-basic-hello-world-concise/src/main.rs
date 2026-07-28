/// Build a personalized greeting string.
///
/// Takes a name slice and returns a `String` so callers own the result.
fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to Rust.", name)
}

fn main() {
    let name = "Rustacean";
    let year: u32 = 2026;

    println!("Hello, {}!", name);
    println!("You're learning Rust in {}. Great choice!", year);

    let greeting = greet(name);
    println!("{}", greeting);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greet_returns_expected_message() {
        let result = greet("Alice");
        assert_eq!(result, "Hello, Alice! Welcome to Rust.");
    }

    #[test]
    fn test_greet_with_empty_name() {
        let result = greet("");
        assert_eq!(result, "Hello, ! Welcome to Rust.");
    }
}
