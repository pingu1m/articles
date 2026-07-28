/// Greets a user by name, borrowing the string slice.
/// This is the idiomatic Rust approach — the caller keeps ownership.
pub fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to Rust.", name)
}

/// Greets a user by name, taking ownership of the `String`.
/// After this call the caller can no longer use the original `name`.
pub fn greet_owned(name: String) -> String {
    format!("Hello, {}! You gave me ownership.", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_returns_expected_message() {
        let result = greet("Alice");
        assert_eq!(result, "Hello, Alice! Welcome to Rust.");
    }

    #[test]
    fn greet_owned_returns_expected_message() {
        let name = String::from("Bob");
        let result = greet_owned(name);
        assert_eq!(result, "Hello, Bob! You gave me ownership.");
        // `name` is no longer usable here — ownership was moved.
    }

    #[test]
    fn greet_with_empty_name() {
        let result = greet("");
        assert_eq!(result, "Hello, ! Welcome to Rust.");
    }
}
