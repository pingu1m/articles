// hello_greeting.rs — greeting logic and its unit tests

/// Returns a personalised greeting string for the given name.
///
/// # Examples
///
/// ```
/// assert_eq!(greet("Alice"), "Hello, Alice!");
/// ```
pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::greet;

    #[test]
    fn greet_returns_correct_string() {
        assert_eq!(greet("Alice"), "Hello, Alice!");
    }

    #[test]
    fn greet_works_for_different_names() {
        assert_eq!(greet("Bob"), "Hello, Bob!");
        assert_eq!(greet("World"), "Hello, World!");
    }
}
