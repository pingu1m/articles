/// Returns a personalised greeting string for the given name.
///
/// # Arguments
/// * `name` - A string slice holding the name to greet.
///
/// # Examples
/// ```
/// let msg = hello_greeting::greet("Alice");
/// assert_eq!(msg, "Hello, Alice!");
/// ```
pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

fn main() {
    // Call greet with a hard-coded name and print the result.
    let message = greet("World");
    println!("{}", message);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_returns_expected_string() {
        // Verify that greet produces the correct greeting format.
        assert_eq!(greet("Alice"), "Hello, Alice!");
    }

    #[test]
    fn greet_with_world() {
        // The canonical "Hello, World!" case.
        assert_eq!(greet("World"), "Hello, World!");
    }

    #[test]
    fn greet_with_empty_string() {
        // Edge case: an empty name still produces a well-formed string.
        assert_eq!(greet(""), "Hello, !");
    }
}
