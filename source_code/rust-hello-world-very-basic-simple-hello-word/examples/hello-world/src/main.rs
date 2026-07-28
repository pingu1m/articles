fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    #[test]
    fn hello_world_runs_successfully() {
        let output = Command::new(env!("CARGO"))
            .args(["run", "-p", "hello-world"])
            .output()
            .expect("failed to execute cargo run");

        assert!(output.status.success(), "process exited with non-zero status");

        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.contains("Hello, world!"),
            "expected stdout to contain 'Hello, world!', got: {stdout}"
        );
    }
}
