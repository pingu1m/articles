//! Integration tests for the `cargo_run_demo` binary.
//!
//! The binary prints two lines:
//!   1. `Program: cargo_run_demo`
//!   2. `Hello from Cargo!`
//!
//! We verify both lines are present and appear in the correct order.

use std::process::Command;

/// Returns the path to the compiled `cargo_run_demo` binary.
fn binary_path() -> &'static str {
    env!("CARGO_BIN_EXE_cargo_run_demo")
}

#[test]
fn stdout_contains_program_name_line() {
    let output = Command::new(binary_path())
        .output()
        .expect("failed to run cargo_run_demo binary");

    assert!(output.status.success(), "binary exited with error");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Program: cargo_run_demo"),
        "expected 'Program: cargo_run_demo' in stdout, got: {stdout:?}"
    );
}

#[test]
fn stdout_contains_hello_line() {
    let output = Command::new(binary_path())
        .output()
        .expect("failed to run cargo_run_demo binary");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Hello from Cargo!"),
        "expected 'Hello from Cargo!' in stdout, got: {stdout:?}"
    );
}

#[test]
fn program_name_line_appears_before_hello_line() {
    let output = Command::new(binary_path())
        .output()
        .expect("failed to run cargo_run_demo binary");

    let stdout = String::from_utf8_lossy(&output.stdout);

    let pos_program = stdout
        .find("Program:")
        .expect("'Program:' not found in stdout");
    let pos_hello = stdout
        .find("Hello from Cargo!")
        .expect("'Hello from Cargo!' not found in stdout");

    assert!(
        pos_program < pos_hello,
        "'Program:' line should appear before 'Hello from Cargo!' line"
    );
}

#[test]
fn stdout_equals_expected_output() {
    let output = Command::new(binary_path())
        .output()
        .expect("failed to run cargo_run_demo binary");

    let stdout = String::from_utf8(output.stdout).expect("stdout was not valid UTF-8");
    let expected = "Program: cargo_run_demo\nHello from Cargo!\n";
    assert_eq!(stdout, expected, "unexpected stdout: {stdout:?}");
}
