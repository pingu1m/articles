// src/main.rs — Your very first Rust program!
//
// Every Rust program starts execution in a function called `main`.
// The `println!` macro prints text to the terminal (standard output),
// automatically appending a newline at the end.

/// Entry point of the program.
fn main() {
    // The `println!` macro writes a line of text to stdout.
    // The `!` tells us this is a macro, not a regular function.
    println!("Hello, World!");
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use std::process::Command;

    /// Build and run the binary, then assert that stdout contains
    /// the expected greeting.
    #[test]
    fn output_contains_hello_world() {
        // Locate the cargo executable (respects the CARGO env var set by
        // `cargo test`).
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());

        // Run `cargo run` for this package.  We use `--quiet` so that
        // Cargo's own compilation messages don't pollute stdout.
        let output = Command::new(cargo)
            .args(["run", "--quiet", "--package", "hello_world"])
            .output()
            .expect("failed to execute cargo run");

        let stdout = String::from_utf8_lossy(&output.stdout);

        assert!(
            stdout.contains("Hello, World!"),
            "Expected stdout to contain \"Hello, World!\", got: {stdout}"
        );
    }
}
