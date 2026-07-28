// hello_world – Example 1
//
// Demonstrates: the minimal `fn main` entry point and the `println!` macro.
//
// `fn main` is the program's entry point – every Rust binary must have one.
// `println!` is a *macro* (note the `!`). It formats its arguments and writes
// the result to standard output, appending a newline character.

use std::io::Write;

fn main() {
    println!("Hello, World!");
}

// ---------------------------------------------------------------------------
// Helper used by both `main` and the test suite.
//
// We separate the "what to print" logic from the "where to print it" concern
// so that tests can inject any `Write` implementor (e.g. a `Vec<u8>`) instead
// of relying on capturing real stdout.
// ---------------------------------------------------------------------------

/// Write the hello-world greeting to `out`.
///
/// Accepts anything that implements [`std::io::Write`], which lets the test
/// suite pass a `Vec<u8>` buffer and inspect the bytes directly.
pub fn write_greeting(out: &mut impl Write) -> std::io::Result<()> {
    writeln!(out, "Hello, World!")
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::write_greeting;

    /// Verify that `write_greeting` produces exactly the expected bytes.
    #[test]
    fn greeting_output_is_correct() {
        let mut buf: Vec<u8> = Vec::new();
        write_greeting(&mut buf).expect("write should succeed");

        let output = String::from_utf8(buf).expect("output must be valid UTF-8");
        assert_eq!(output, "Hello, World!\n");
    }

    /// Confirm the greeting contains the canonical phrase.
    #[test]
    fn greeting_contains_hello_world() {
        let mut buf: Vec<u8> = Vec::new();
        write_greeting(&mut buf).unwrap();

        let output = String::from_utf8(buf).unwrap();
        assert!(
            output.contains("Hello, World!"),
            "expected 'Hello, World!' in output, got: {output:?}"
        );
    }
}
