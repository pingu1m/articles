use std::collections::HashMap;
use std::num::ParseIntError;

/// Parses a string into an age, returning an error if the input
/// is not a valid number or falls outside the 0–150 range.
fn parse_age(input: &str) -> Result<u8, String> {
    let age: u8 = input
        .trim()
        .parse()
        .map_err(|e: ParseIntError| e.to_string())?;

    if age > 150 {
        return Err(format!("age {} is out of range (0-150)", age));
    }
    Ok(age)
}

/// Looks up a user's nickname from a directory.
/// Returns a default when the key is missing—no panics, no unwrap.
fn lookup_nickname(directory: &HashMap<String, String>, user: &str) -> String {
    directory
        .get(user)
        .cloned()
        .unwrap_or_else(|| "anonymous".to_string())
}

/// Demonstrates chaining Result with the `?` operator:
/// parse the age, then build a greeting that includes an optional nickname.
fn greet(name: &str, age_str: &str, nicknames: &HashMap<String, String>) -> Result<String, String> {
    let age = parse_age(age_str)?;
    let nick = lookup_nickname(nicknames, name);
    Ok(format!("{} (aka {}) is {} years old", name, nick, age))
}

fn main() {
    let mut nicknames = HashMap::new();
    nicknames.insert("Alice".to_string(), "Ali".to_string());

    match greet("Alice", "30", &nicknames) {
        Ok(msg) => println!("{msg}"),
        Err(e) => eprintln!("Error: {e}"),
    }

    match greet("Bob", "not_a_number", &nicknames) {
        Ok(msg) => println!("{msg}"),
        Err(e) => eprintln!("Error: {e}"),
    }

    // Option-based lookup: pattern match instead of unwrap
    let maybe_nick: Option<&String> = nicknames.get("Charlie");
    match maybe_nick {
        Some(nick) => println!("Charlie's nickname is {nick}"),
        None => println!("Charlie has no nickname on file"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_age_valid() {
        assert_eq!(parse_age("25"), Ok(25));
        assert_eq!(parse_age("  0  "), Ok(0));
        assert_eq!(parse_age("150"), Ok(150));
    }

    #[test]
    fn parse_age_not_a_number() {
        assert!(parse_age("abc").is_err());
        assert!(parse_age("").is_err());
    }

    #[test]
    fn parse_age_negative_is_err() {
        // u8 cannot represent negatives, so parsing "-1" must fail
        assert!(parse_age("-1").is_err());
    }

    #[test]
    fn parse_age_overflow() {
        // 256 overflows u8
        assert!(parse_age("256").is_err());
    }

    #[test]
    fn lookup_existing_nickname() {
        let mut dir = HashMap::new();
        dir.insert("Alice".to_string(), "Ali".to_string());
        assert_eq!(lookup_nickname(&dir, "Alice"), "Ali");
    }

    #[test]
    fn lookup_missing_returns_default() {
        let dir = HashMap::new();
        assert_eq!(lookup_nickname(&dir, "Ghost"), "anonymous");
    }

    #[test]
    fn greet_happy_path() {
        let mut nicks = HashMap::new();
        nicks.insert("Alice".to_string(), "Ali".to_string());
        let result = greet("Alice", "30", &nicks);
        assert_eq!(result, Ok("Alice (aka Ali) is 30 years old".to_string()));
    }

    #[test]
    fn greet_invalid_age_propagates_error() {
        let nicks = HashMap::new();
        let result = greet("Bob", "xyz", &nicks);
        assert!(result.is_err());
    }

    #[test]
    fn greet_missing_nickname_uses_default() {
        let nicks = HashMap::new();
        let result = greet("Eve", "22", &nicks);
        assert_eq!(result, Ok("Eve (aka anonymous) is 22 years old".to_string()));
    }

    #[test]
    fn option_none_case() {
        let dir: HashMap<String, String> = HashMap::new();
        let result: Option<&String> = dir.get("nobody");
        assert!(result.is_none());
    }
}
