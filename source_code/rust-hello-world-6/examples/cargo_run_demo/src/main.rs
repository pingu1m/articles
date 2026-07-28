//! # cargo_run_demo
//!
//! Demonstrates the difference between `cargo run` and `cargo build`, and
//! shows how to interpret Cargo's compile-time output.
//!
//! ## cargo build vs cargo run
//!
//! ```text
//! $ cargo build
//!    Compiling cargo_run_demo v0.1.0 (.../cargo_run_demo)
//!     Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.42s
//!
//! $ cargo run
//!    Compiling cargo_run_demo v0.1.0 (.../cargo_run_demo)   ← Cargo lines
//!     Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.41s
//!      Running `target/debug/cargo_run_demo`                ← Cargo line
//! Program: cargo_run_demo                                   ← your output
//! Hello from Cargo!                                         ← your output
//! ```
//!
//! Only the last two lines come from the program itself; everything above is
//! printed by Cargo to *stderr* (so it won't appear when you redirect stdout).

fn main() {
    // Print the package name embedded at compile time.
    // This is the first line of the program's own output.
    let program_name = env!("CARGO_PKG_NAME");
    println!("Program: {program_name}");

    // Print a second line to show that Cargo's compile lines are separate
    // from the program's output.
    println!("Hello from Cargo!");
}
