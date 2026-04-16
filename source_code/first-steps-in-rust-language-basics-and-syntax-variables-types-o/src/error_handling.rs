/// Parses a string as i64, doubles it, and returns the result.
/// The `?` operator propagates the error early if parsing fails.
pub fn parse_and_double(input: &str) -> Result<i64, String> {
    let n: i64 = input
        .trim()
        .parse()
        .map_err(|e| format!("cannot parse '{input}': {e}"))?;
    Ok(n * 2)
}

/// Simulates a user lookup — returns None when the id is unknown.
pub fn find_user(id: u32) -> Option<&'static str> {
    match id {
        1 => Some("Alice"),
        2 => Some("Bob"),
        42 => Some("Charlie"),
        _ => None,
    }
}

pub fn run() {
    // Result: success path
    match parse_and_double("21") {
        Ok(val) => println!("21 doubled = {val}"),
        Err(e) => println!("error: {e}"),
    }

    // Result: error path
    match parse_and_double("abc") {
        Ok(val) => println!("abc doubled = {val}"),
        Err(e) => println!("error: {e}"),
    }

    // Option: present vs absent
    for id in [1, 2, 99] {
        match find_user(id) {
            Some(name) => println!("user {id} = {name}"),
            None => println!("user {id} not found"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_and_double_valid() {
        assert_eq!(parse_and_double("21"), Ok(42));
    }

    #[test]
    fn test_parse_and_double_negative() {
        assert_eq!(parse_and_double("-5"), Ok(-10));
    }

    #[test]
    fn test_parse_and_double_invalid() {
        let result = parse_and_double("abc");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("cannot parse"));
    }

    #[test]
    fn test_parse_and_double_whitespace() {
        assert_eq!(parse_and_double("  7  "), Ok(14));
    }

    #[test]
    fn test_find_user_some() {
        assert_eq!(find_user(1), Some("Alice"));
        assert_eq!(find_user(42), Some("Charlie"));
    }

    #[test]
    fn test_find_user_none() {
        assert_eq!(find_user(999), None);
    }
}
