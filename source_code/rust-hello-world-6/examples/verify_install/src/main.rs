//! # verify_install
//!
//! Demonstrates that `rustc` and `cargo` are available after a `rustup`
//! installation. The program prints version information embedded at
//! compile time via the `env!` macro.
//!
//! ## Typical shell session after `rustup` installation
//!
//! ```text
//! $ rustc --version
//! rustc 1.78.0 (9b00956e5 2024-04-29)
//!
//! $ cargo --version
//! cargo 1.78.0 (54d8815d0 2024-03-26)
//! ```
//!
//! The exact version strings depend on the channel (stable / beta / nightly)
//! and the installation date; the important thing is that both commands are
//! found on PATH without errors.

fn main() {
    // `env!` is a compile-time macro that reads an environment variable set
    // by Cargo when it builds the crate.  `CARGO_PKG_VERSION` is always
    // present, so this never fails at compile time.
    let pkg_version = env!("CARGO_PKG_VERSION");

    println!("Hello from verify_install v{pkg_version}!");
    println!("If you can read this, rustc and cargo are working correctly.");
    println!("Run `rustc --version` and `cargo --version` to confirm.");
}
