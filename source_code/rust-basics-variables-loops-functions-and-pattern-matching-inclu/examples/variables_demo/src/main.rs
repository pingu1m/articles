//! Entry point for the variables_demo crate.
//! Runs the demo functions from the `variables_demo` module to produce
//! observable output when executed with `cargo run -p variables_demo`.

pub mod variables_demo;

use variables_demo::{
    demonstrate_const, demonstrate_mutability, demonstrate_shadowing,
    demonstrate_type_shadowing,
};

fn main() {
    println!("=== Variables Demo ===\n");

    println!("-- Immutable & mutable bindings --");
    let result = demonstrate_mutability();
    println!("Accumulated total: {result}\n");

    println!("-- Shadowing (same type) --");
    let shadowed = demonstrate_shadowing();
    println!("Shadowed value: {shadowed}\n");

    println!("-- Shadowing (type change: &str → usize) --");
    let length = demonstrate_type_shadowing();
    println!("String length via shadowing: {length}\n");

    println!("-- Constants --");
    demonstrate_const();
}
