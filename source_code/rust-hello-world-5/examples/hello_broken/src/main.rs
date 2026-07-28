// hello_broken – Example 3
//
// Demonstrates: intentional compiler errors in `println!` and how to read and
// fix the resulting diagnostics.
//
// ═══════════════════════════════════════════════════════════════════════════
// THE BROKEN CODE (shown as a comment so the crate stays compilable)
// ═══════════════════════════════════════════════════════════════════════════
//
// The snippet below has two common mistakes:
//   1. Too many `{}` placeholders for the number of arguments supplied.
//   2. A stray argument with no matching placeholder.
//
// ```rust
// fn main() {
//     // BUG 1: two placeholders but only one argument
//     println!("Hello, {}! You are {} years old.", "Alice");
//
//     // BUG 2: one placeholder but two arguments
//     println!("Hello, {}!", "Bob", 42);
// }
// ```
//
// ═══════════════════════════════════════════════════════════════════════════
// COMPILER OUTPUT for the broken code (`cargo build`)
// ═══════════════════════════════════════════════════════════════════════════
//
// error: 2 positional arguments in format string, but there is 1 argument
//  --> src/main.rs:4:5
//   |
// 4 |     println!("Hello, {}! You are {} years old.", "Alice");
//   |               ^^           ^^                    ------- argument
//   |
//   = note: positional arguments are zero-based
//
// error: argument never used
//  --> src/main.rs:7:37
//   |
// 7 |     println!("Hello, {}!", "Bob", 42);
//   |               ^^           ---  -- argument never used
//   |
//   = note: `{integer}` can also be written as `{0}` if you want to use
//           one argument multiple times
//
// error: could not compile `hello_broken` due to 2 previous errors
//
// ═══════════════════════════════════════════════════════════════════════════
// HOW TO READ THE DIAGNOSTICS
// ═══════════════════════════════════════════════════════════════════════════
//
// • The first line of each error names the problem clearly.
// • The `-->` line gives the exact file, line, and column.
// • `^^^` carets highlight the relevant tokens in the source.
// • The note at the end often suggests a concrete fix.
//
// Fix strategy:
//   • Count placeholders (`{}`) in the format string.
//   • Count the arguments after the format string.
//   • They must match exactly (unless you use positional indices like `{0}`).
//
// ═══════════════════════════════════════════════════════════════════════════
// CORRECTED VERSION (the code that actually compiles and runs)
// ═══════════════════════════════════════════════════════════════════════════

use std::io::Write;

fn main() {
    // FIX 1: provide both arguments – one per `{}` placeholder.
    println!("Hello, {}! You are {} years old.", "Alice", 30);

    // FIX 2: remove the extra argument so the count matches the single `{}`.
    println!("Hello, {}!", "Bob");
}

// ---------------------------------------------------------------------------
// Helper – same pattern as hello_world: accept any `Write` so tests can
// capture output without touching real stdout.
// ---------------------------------------------------------------------------

/// Write the corrected greeting lines to `out`.
pub fn write_corrected(out: &mut impl Write) -> std::io::Result<()> {
    writeln!(out, "Hello, {}! You are {} years old.", "Alice", 30)?;
    writeln!(out, "Hello, {}!", "Bob")?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::write_corrected;

    /// The full output of the corrected program must match exactly.
    #[test]
    fn corrected_output_matches_expected() {
        let mut buf: Vec<u8> = Vec::new();
        write_corrected(&mut buf).expect("write should succeed");

        let output = String::from_utf8(buf).expect("output must be valid UTF-8");
        let expected = "Hello, Alice! You are 30 years old.\nHello, Bob!\n";
        assert_eq!(
            output, expected,
            "corrected output did not match; got: {output:?}"
        );
    }

    /// Quick check that "Alice" and her age appear together.
    #[test]
    fn alice_line_contains_age() {
        let mut buf: Vec<u8> = Vec::new();
        write_corrected(&mut buf).unwrap();
        let output = String::from_utf8(buf).unwrap();
        assert!(
            output.contains("Alice") && output.contains("30"),
            "expected Alice's age in output; got: {output:?}"
        );
    }

    /// Quick check that Bob's greeting has no stray numbers.
    #[test]
    fn bob_line_is_simple_greeting() {
        let mut buf: Vec<u8> = Vec::new();
        write_corrected(&mut buf).unwrap();
        let output = String::from_utf8(buf).unwrap();
        let bob_line = output
            .lines()
            .find(|l| l.contains("Bob"))
            .expect("should have a line with Bob");
        assert_eq!(bob_line, "Hello, Bob!");
    }
}
