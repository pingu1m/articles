/// Builds a greeting string for the given `name`.
///
/// Demonstrates: typed parameters (`&str`), return type (`-> String`),
/// and Rust's expression-based return (no semicolon on the last expression).
fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

fn main() {
    let message = greet("World");
    println!("{message}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_returns_hello_world() {
        assert_eq!(greet("World"), "Hello, World!");
    }

    #[test]
    fn greet_with_custom_name() {
        assert_eq!(greet("Rust"), "Hello, Rust!");
    }

    #[test]
    fn greet_with_empty_name() {
        assert_eq!(greet(""), "Hello, !");
    }
}
