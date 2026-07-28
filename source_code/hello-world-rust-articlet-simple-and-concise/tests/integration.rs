use std::process::Command;

#[test]
fn hello_world_output_contains_greeting() {
    let binary = env!("CARGO_BIN_EXE_hello-world-rust");
    let mut child = Command::new(binary)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to start binary");

    // Pipe a name into stdin so the interactive loop completes.
    use std::io::Write;
    if let Some(ref mut stdin) = child.stdin {
        stdin.write_all(b"Alice\n").expect("Failed to write stdin");
    }

    let output = child.wait_with_output().expect("Failed to wait on child");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(stdout.contains("Hello, world!"), "Missing Hello, world!");
    assert!(
        stdout.contains("Hello, Alice! Welcome to Rust."),
        "Missing greeter output. Got: {stdout}"
    );
}

#[test]
fn rejects_empty_name_then_accepts_valid() {
    let binary = env!("CARGO_BIN_EXE_hello-world-rust");
    let mut child = Command::new(binary)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to start binary");

    use std::io::Write;
    if let Some(ref mut stdin) = child.stdin {
        // First send empty line, then a valid name.
        stdin.write_all(b"\nBob\n").expect("Failed to write stdin");
    }

    let output = child.wait_with_output().expect("Failed to wait on child");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        stdout.contains("Name cannot be empty"),
        "Should reject empty name. Got: {stdout}"
    );
    assert!(
        stdout.contains("Hello, Bob! Welcome to Rust."),
        "Should greet Bob. Got: {stdout}"
    );
}
