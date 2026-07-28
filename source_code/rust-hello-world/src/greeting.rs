/// Builds a greeting string for the given name.
///
/// Note: the last expression (without a semicolon) is the return value —
/// no `return` keyword needed.
pub fn greet(name: &str) -> String {
    format!("Hello, {name}! Welcome to Rust.")
}

/// Builds a formal greeting with a title.
pub fn greet_with_title(title: &str, name: &str) -> String {
    let base = greet(name);
    format!("{base} (Title: {title})")
}

/// Prints a greeting to stdout — used from main.
pub fn run_greeting_demo() {
    let message = greet("Rustacean");
    println!("{message}");

    let formal = greet_with_title("Engineer", "Rustacean");
    println!("{formal}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greet_basic() {
        assert_eq!(greet("Rustacean"), "Hello, Rustacean! Welcome to Rust.");
    }

    #[test]
    fn test_greet_empty_name() {
        assert_eq!(greet(""), "Hello, ! Welcome to Rust.");
    }

    #[test]
    fn test_greet_with_title() {
        let result = greet_with_title("Dr", "Alice");
        assert_eq!(result, "Hello, Alice! Welcome to Rust. (Title: Dr)");
    }
}
