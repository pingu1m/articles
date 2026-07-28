use std::io::{self, Write};

/// Reads a name from stdin after printing a prompt.
/// Returns the trimmed input as an owned `String`.
pub fn read_name() -> String {
    let mut name = String::new();
    print!("Enter your name: ");
    io::stdout().flush().expect("Failed to flush stdout");
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");
    name.trim().to_string()
}

/// Pure validation helper — easy to test without stdin.
pub fn clean_input(raw: &str) -> String {
    raw.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_input_trims_whitespace() {
        assert_eq!(clean_input("  Alice  \n"), "Alice");
    }

    #[test]
    fn clean_input_handles_empty_string() {
        assert_eq!(clean_input("   "), "");
    }

    #[test]
    fn clean_input_preserves_inner_spaces() {
        assert_eq!(clean_input("  Jane Doe  "), "Jane Doe");
    }
}
