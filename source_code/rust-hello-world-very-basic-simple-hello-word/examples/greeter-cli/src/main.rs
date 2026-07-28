use std::io;

/// Build a personalized greeting from a name.
fn greet(name: &str) -> String {
    let upper_name = name.to_uppercase();
    format!("Hello, {}! Welcome to Rust.", upper_name)
}

/// Count the number of bytes in a string slice.
fn char_count(text: &str) -> usize {
    text.len()
}

fn main() {
    println!("=== Greeter CLI ===");
    println!("What is your name?");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let name = input.trim();

    let greeting = greet(name);
    let length = char_count(name);

    println!("\n--- Output ---");
    println!("{greeting}");
    println!("Your name has {length} character(s).");
    println!("--- End ---");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greet_simple_name() {
        assert_eq!(greet("alice"), "Hello, ALICE! Welcome to Rust.");
    }

    #[test]
    fn test_greet_mixed_case() {
        assert_eq!(greet("Bob"), "Hello, BOB! Welcome to Rust.");
    }

    #[test]
    fn test_greet_empty_name() {
        assert_eq!(greet(""), "Hello, ! Welcome to Rust.");
    }

    #[test]
    fn test_char_count_regular() {
        assert_eq!(char_count("alice"), 5);
    }

    #[test]
    fn test_char_count_empty() {
        assert_eq!(char_count(""), 0);
    }

    #[test]
    fn test_char_count_with_spaces() {
        assert_eq!(char_count("hello world"), 11);
    }
}
