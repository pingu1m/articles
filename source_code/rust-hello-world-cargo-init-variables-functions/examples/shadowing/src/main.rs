/// Demonstrates Rust's shadowing feature — re-binding a name to a new value
/// (and even a new type) without `mut`.

fn parse_port(input: &str) -> u32 {
    // `value` starts as a string slice (&str)
    let value = input;
    // Shadow `value` with the parsed integer (u32).
    // This is NOT mutation — it's a brand-new binding that happens to reuse
    // the same name. The compiler treats each `let` as a distinct variable,
    // so the type is allowed to change from `&str` to `u32`.
    let value: u32 = value.trim().parse().expect("invalid port number");
    value
}

fn main() {
    // --- Example 1: Shadowing changes the type ---
    let port = "8080";
    let port: u32 = port.trim().parse().expect("invalid port number");
    println!("Listening on port {port}");

    // --- Example 2: Shadowing inside a block narrows scope ---
    let label = "outer";
    {
        // This `label` shadows the outer one only within this block.
        // Once the block ends, the outer `label` is visible again.
        // With `mut` you'd still be modifying the *same* binding (and it
        // would have to keep the same type). Shadowing creates an entirely
        // new binding whose lifetime is limited to this scope.
        let label = label.to_uppercase();
        println!("inside block: {label}"); // "OUTER"
    }
    println!("after block:  {label}"); // "outer" — the original is untouched

    // --- Example 3: Successive narrowing ---
    let spaces = "     ";
    let spaces = spaces.len(); // shadow &str → usize
    println!("counted {spaces} spaces");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_port_returns_numeric_value() {
        assert_eq!(parse_port("8080"), 8080);
    }

    #[test]
    fn parse_port_trims_whitespace() {
        assert_eq!(parse_port("  3000  "), 3000);
    }

    #[test]
    fn shadowing_changes_type() {
        let input = "42";
        // After shadowing, `input` is a u32, not a &str.
        let input: u32 = input.parse().unwrap();
        assert_eq!(input, 42_u32);
    }

    #[test]
    fn shadowing_in_block_does_not_affect_outer() {
        let name = "hello";
        {
            let name = name.to_uppercase();
            assert_eq!(name, "HELLO");
        }
        // Outer binding is still the original &str
        assert_eq!(name, "hello");
    }

    #[test]
    fn successive_shadowing_narrows_type() {
        let data = "rust";
        let data = data.len(); // &str → usize
        assert_eq!(data, 4);
    }
}
