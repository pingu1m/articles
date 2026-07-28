//! Entry point for the loops_demo crate.
//! Runs the demo functions from the `loops_demo` module to produce
//! observable output when executed with `cargo run -p loops_demo`.

pub mod loops_demo;

use loops_demo::{
    for_range_sum, for_iterator_product, loop_break_value, while_countdown,
    labeled_nested_loop,
};

fn main() {
    println!("=== Loops Demo ===\n");

    println!("-- loop: break returning a value --");
    let result = loop_break_value(10);
    println!("  loop result: {result}\n");

    println!("-- while: countdown from 5 --");
    let steps = while_countdown(5);
    println!("  countdown steps: {steps}\n");

    println!("-- for: sum of 1..=100 --");
    let sum = for_range_sum(1, 100);
    println!("  1 + 2 + … + 100 = {sum}\n");

    println!("-- for: product over iterator --");
    let product = for_iterator_product(&[1, 2, 3, 4, 5]);
    println!("  1 × 2 × 3 × 4 × 5 = {product}\n");

    println!("-- labeled break: exit outer loop --");
    let (row, col) = labeled_nested_loop(5);
    println!("  found at row={row}, col={col}");
}
