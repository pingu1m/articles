// hello_greeting/src/main.rs
//
// Demonstrates:
//   • Defining a simple function that returns a `String`
//   • Calling that function from `main` and printing its result
//   • Writing an inline unit test with `assert_eq!`

/// Returns a personalised greeting for the given `name`.
///
/// # Examples
/// ```
/// // (doc-test — also run by `cargo test`)
/// // Not directly callable here because this is a binary crate,
/// // but the unit tests below exercise the same logic.
/// ```
fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to Rust.", name)
}

fn main() {
    // Call our helper function and print the result.
    let message = greet("Rustacean");
    println!("{}", message);
}

// ---------------------------------------------------------------------------
// Unit tests — only compiled and run when `cargo test` is invoked.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    // Bring the outer-module function into scope.
    use super::greet;

    #[test]
    fn greet_returns_expected_string() {
        // `assert_eq!` checks left == right and prints both sides on failure,
        // making test output easy to debug.
        assert_eq!(
            greet("Rustacean"),
            "Hello, Rustacean! Welcome to Rust."
        );
    }

    #[test]
    fn greet_works_with_different_names() {
        // A second test case to show that the function is general.
        assert_eq!(
            greet("Alice"),
            "Hello, Alice! Welcome to Rust."
        );
    }
}
