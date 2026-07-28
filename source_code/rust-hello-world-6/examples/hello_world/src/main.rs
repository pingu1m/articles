//! # hello_world
//!
//! The canonical first program every Rust developer writes.
//!
//! ## What each part means
//!
//! ```text
//! fn main() {          // ← entry point; every executable starts here
//!     println!(        // ← a macro (note the `!`) that writes to stdout
//!         "Hello, world!"  // ← the string to print; \n is added automatically
//!     );
//! }                    // ← end of main
//! ```

/// Entry point of the hello_world program.
///
/// Prints the canonical greeting to standard output.
fn main() {
    // `println!` is a macro — the `!` distinguishes macros from functions.
    // It writes the formatted string to stdout and appends a newline (\n).
    println!("Hello, world!");
}
