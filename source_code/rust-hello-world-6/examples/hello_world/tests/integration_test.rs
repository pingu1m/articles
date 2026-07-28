//! Integration tests for the `hello_world` binary.
//!
//! We run the compiled binary (whose path is provided by Cargo via the
//! `CARGO_BIN_EXE_hello_world` env var) and verify that stdout equals
//! exactly `"Hello, world!\n"`.

use std::process::Command;

/// Returns the path to the compiled `hello_world` binary.
fn binary_path() -> &'static str {
    env!("CARGO_BIN_EXE_hello_world")
}

#[test]
fn stdout_equals_hello_world() {
    let output = Command::new(binary_path())
        .output()
        .expect("failed to run hello_world binary");

    assert!(output.status.success(), "binary exited with error");

    let stdout = String::from_utf8(output.stdout).expect("stdout was not valid UTF-8");

    // The canonical greeting — including the trailing newline added by println!
    assert_eq!(
        stdout, "Hello, world!\n",
        "unexpected stdout: {stdout:?}"
    );
}

#[test]
fn stderr_is_empty() {
    let output = Command::new(binary_path())
        .output()
        .expect("failed to run hello_world binary");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.is_empty(),
        "expected empty stderr, got: {stderr:?}"
    );
}
