/// Demonstrates `println!` macro with multiple format specifiers.
///
/// `println!` is a *macro* (note the `!`) — not a function. This matters because
/// macros can accept a variable number of arguments with heterogeneous types,
/// something a regular Rust function cannot do without generics or trait objects.
///
/// Below we showcase the most common format specifiers you'll reach for daily.
fn main() {
    // --- 1. Basic Display formatting with `{}` ---
    // Uses the `Display` trait (the "human-friendly" representation).
    let language = "Rust";
    println!("Hello, {}!", language); // Hello, Rust!

    // --- 2. Debug formatting with `{:?}` ---
    // Uses the `Debug` trait — great for inspecting data structures.
    let primes = vec![2, 3, 5, 7, 11];
    println!("Primes: {:?}", primes); // Primes: [2, 3, 5, 7, 11]

    // --- 3. Pretty-printed debug with `{:#?}` ---
    #[derive(Debug)]
    struct Point { x: f64, y: f64 }
    let origin = Point { x: 0.0, y: 0.0 };
    println!("Origin (pretty): {:#?}", origin);

    // --- 4. Named arguments ---
    // You can bind names directly inside the format string.
    let name = "Alice";
    let age = 30;
    println!("{name} is {age} years old"); // Alice is 30 years old

    // --- 5. Numeric formatting: width, precision, padding ---
    let pi = std::f64::consts::PI;
    println!("Pi ≈ {:.4}", pi);          // 4 decimal places  → 3.1416
    println!("Padded: {:>10.2}", pi);     // right-aligned, width 10, 2 decimals
    println!("Zero-padded: {:06.2}", pi); // zero-padded, width 6, 2 decimals → 003.14

    // --- 6. Binary, octal, hex ---
    let n = 255u8;
    println!("Decimal: {n}, Binary: {n:b}, Octal: {n:o}, Hex: {n:x}, HEX: {n:X}");
}

// ---------------------------------------------------------------------------
// Helper: produce the same lines programmatically so tests can verify output.
// ---------------------------------------------------------------------------

/// Returns a `Vec<String>` containing the lines that `main` would print.
///
/// Keeping this in sync with `main` makes the test a reliable contract.
fn expected_output_lines() -> Vec<String> {
    let pi = std::f64::consts::PI;
    vec![
        format!("Hello, {}!", "Rust"),
        format!("Primes: {:?}", vec![2, 3, 5, 7, 11]),
        // Pretty-printed debug spans multiple lines; we'll match the first line.
        "Origin (pretty): Point {".to_string(),
        format!("{} is {} years old", "Alice", 30),
        format!("Pi ≈ {:.4}", pi),
        format!("Padded: {:>10.2}", pi),
        format!("Zero-padded: {:06.2}", pi),
        format!(
            "Decimal: {}, Binary: {:b}, Octal: {:o}, Hex: {:x}, HEX: {:X}",
            255u8, 255u8, 255u8, 255u8, 255u8
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    /// Captures the stdout of the binary and checks that every expected line
    /// appears in the output.
    ///
    /// This is an *integration-style* test that exercises the real `main`
    /// through `cargo run`, guaranteeing that what the reader sees in the
    /// article actually compiles and prints the documented output.
    #[test]
    fn output_contains_expected_lines() {
        // Build & run the binary, capturing stdout.
        let output = Command::new(env!("CARGO"))
            .args(["run", "-p", "println_formatting", "--quiet"])
            .output()
            .expect("failed to execute println_formatting binary");

        assert!(
            output.status.success(),
            "Binary exited with error: {}",
            String::from_utf8_lossy(&output.stderr)
        );

        let stdout = String::from_utf8_lossy(&output.stdout);

        for expected in expected_output_lines() {
            assert!(
                stdout.contains(&expected),
                "Missing expected line in stdout.\n  expected to find: {expected:?}\n  full stdout:\n{stdout}"
            );
        }
    }

    /// Quick unit-level sanity check that our helper itself is consistent.
    #[test]
    fn expected_lines_are_nonempty() {
        let lines = expected_output_lines();
        assert!(
            lines.len() >= 8,
            "Expected at least 8 output lines, got {}",
            lines.len()
        );
    }
}
