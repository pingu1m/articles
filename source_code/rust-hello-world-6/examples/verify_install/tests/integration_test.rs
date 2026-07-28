//! Integration tests for the `verify_install` binary.
//!
//! These tests invoke the compiled binary and inspect its stdout to confirm
//! that the expected greeting is present — proving that both `rustc` and
//! `cargo` are working correctly.
//!
//! Cargo automatically sets the `CARGO_BIN_EXE_verify_install` environment
//! variable (available via the `env!` macro) to the path of the compiled
//! binary when running integration tests, so we don't need to shell out to
//! `cargo build` here.

use std::process::Command;

/// Returns the path to the compiled `verify_install` binary.
///
/// Cargo sets `CARGO_BIN_EXE_<name>` for each `[[bin]]` target when building
/// integration tests, so we can retrieve it at compile time.
fn binary_path() -> &'static str {
    env!("CARGO_BIN_EXE_verify_install")
}

#[test]
fn binary_runs_without_error() {
    let output = Command::new(binary_path())
        .output()
        .expect("failed to run verify_install binary");

    assert!(
        output.status.success(),
        "binary exited with non-zero status: {:?}",
        output.status
    );
}

#[test]
fn stdout_contains_hello() {
    let output = Command::new(binary_path())
        .output()
        .expect("failed to run verify_install binary");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Hello"),
        "expected stdout to contain 'Hello', got: {stdout:?}"
    );
}

#[test]
fn stdout_mentions_rustc_and_cargo() {
    let output = Command::new(binary_path())
        .output()
        .expect("failed to run verify_install binary");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("rustc") && stdout.contains("cargo"),
        "expected stdout to mention 'rustc' and 'cargo', got: {stdout:?}"
    );
}
