// hello_name – Example 2
//
// Demonstrates: variable bindings with `let`, type inference, and `println!`
// format-string interpolation using `{}` (Display) and `{:?}` (Debug).
//
// Key concepts
// ─────────────
// • `let name = "Alice";`  – immutable variable binding; the compiler infers
//   the type as `&str` (a string slice).
// • `let age: u32 = 30;`   – explicit type annotation with `u32` (unsigned
//   32-bit integer).
// • `{}`   in a format string calls the `Display` trait – human-readable form.
// • `{:?}` in a format string calls the `Debug` trait  – programmer-facing
//   representation (strings gain surrounding quotes, structs show field names).

fn main() {
    // Bind the name as an immutable string slice.
    let name = "Alice";

    // Bind the age with an explicit type annotation.
    let age: u32 = 30;

    // {} uses the Display trait – prints the value as a human-readable string.
    // Output: Hello, my name is Alice.
    println!("Hello, my name is {name}.");

    // {:?} uses the Debug trait – useful for inspecting values during
    // development. For strings it adds surrounding quotes; for integers the
    // output looks the same as Display.
    // Output: Debug view – name: "Alice", age: 30
    println!("Debug view – name: {name:?}, age: {age:?}");
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    /// Helper that formats the greeting the same way `main` does.
    fn make_greeting(name: &str) -> String {
        format!("Hello, my name is {name}.")
    }

    /// Helper that formats the debug line the same way `main` does.
    fn make_debug_line(name: &str, age: u32) -> String {
        format!("Debug view – name: {name:?}, age: {age:?}")
    }

    // ── Display (`{}`) interpolation ────────────────────────────────────────

    #[test]
    fn greeting_uses_display_format() {
        assert_eq!(make_greeting("Alice"), "Hello, my name is Alice.");
    }

    #[test]
    fn greeting_works_with_different_names() {
        assert_eq!(make_greeting("Bob"), "Hello, my name is Bob.");
        assert_eq!(make_greeting("世界"), "Hello, my name is 世界.");
    }

    // ── Debug (`{:?}`) interpolation ────────────────────────────────────────

    #[test]
    fn debug_line_wraps_string_in_quotes() {
        let line = make_debug_line("Alice", 30);
        // {name:?} renders a &str as "Alice" (with surrounding double-quotes).
        assert!(
            line.contains(r#""Alice""#),
            "expected Debug string to be quoted; got: {line:?}"
        );
    }

    #[test]
    fn debug_line_contains_age() {
        let line = make_debug_line("Alice", 30);
        assert!(
            line.contains("30"),
            "expected age 30 in debug line; got: {line:?}"
        );
    }

    #[test]
    fn debug_line_full_match() {
        assert_eq!(
            make_debug_line("Alice", 30),
            r#"Debug view – name: "Alice", age: 30"#
        );
    }
}
