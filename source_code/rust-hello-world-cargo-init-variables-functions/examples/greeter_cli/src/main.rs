use std::io::{self, Write};

/// Validates that a name is non-empty and contains only alphabetic characters or spaces.
/// Borrows the input and returns a trimmed `&str` on success.
fn validate_name(name: &str) -> Result<&str, &str> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("name must not be empty");
    }
    if !trimmed.chars().all(|c| c.is_alphabetic() || c == ' ') {
        return Err("name must contain only letters and spaces");
    }
    Ok(trimmed)
}

/// Builds a personalised greeting string.
/// Demonstrates shadowing: we shadow `name` with a title-cased version,
/// then shadow `greeting` to append punctuation.
fn build_greeting(name: &str) -> String {
    // Shadow `name` with a capitalised form (first letter upper, rest lower per word)
    let name: String = name
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => {
                    let upper: String = first.to_uppercase().collect();
                    let lower: String = chars.as_str().to_lowercase();
                    format!("{}{}", upper, lower)
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ");

    // Shadow `greeting` to progressively build the final message
    let greeting = format!("Hello, {}", name);
    let greeting = format!("{}! Welcome to Rust.", greeting); // shadow again
    greeting
}

fn main() {
    print!("Enter your name: ");
    io::stdout().flush().expect("failed to flush stdout");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("failed to read line");

    match validate_name(&input) {
        Ok(valid_name) => {
            let message = build_greeting(valid_name);
            println!("{}", message);
        }
        Err(e) => {
            eprintln!("Invalid input: {}", e);
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- validate_name tests ---

    #[test]
    fn validate_name_trims_whitespace() {
        assert_eq!(validate_name("  Alice  "), Ok("Alice"));
    }

    #[test]
    fn validate_name_accepts_full_name() {
        assert_eq!(validate_name("Ada Lovelace"), Ok("Ada Lovelace"));
    }

    #[test]
    fn validate_name_rejects_empty() {
        assert_eq!(validate_name(""), Err("name must not be empty"));
    }

    #[test]
    fn validate_name_rejects_only_whitespace() {
        assert_eq!(validate_name("   "), Err("name must not be empty"));
    }

    #[test]
    fn validate_name_rejects_digits() {
        assert_eq!(
            validate_name("R2D2"),
            Err("name must contain only letters and spaces")
        );
    }

    #[test]
    fn validate_name_rejects_punctuation() {
        assert_eq!(
            validate_name("O'Brien"),
            Err("name must contain only letters and spaces")
        );
    }

    // --- build_greeting tests ---

    #[test]
    fn build_greeting_capitalises_single_name() {
        assert_eq!(build_greeting("alice"), "Hello, Alice! Welcome to Rust.");
    }

    #[test]
    fn build_greeting_capitalises_multi_word_name() {
        assert_eq!(
            build_greeting("ada lovelace"),
            "Hello, Ada Lovelace! Welcome to Rust."
        );
    }

    #[test]
    fn build_greeting_handles_already_capitalised() {
        assert_eq!(
            build_greeting("Bob"),
            "Hello, Bob! Welcome to Rust."
        );
    }

    #[test]
    fn build_greeting_normalises_shouting() {
        assert_eq!(
            build_greeting("ALICE"),
            "Hello, Alice! Welcome to Rust."
        );
    }
}
