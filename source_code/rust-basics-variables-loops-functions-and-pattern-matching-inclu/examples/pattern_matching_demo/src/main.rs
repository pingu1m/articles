//! Entry point for the pattern_matching_demo crate.
//! Runs the demo functions from the `pattern_matching_demo` module to produce
//! observable output when executed with `cargo run -p pattern_matching_demo`.

pub mod pattern_matching_demo;

use pattern_matching_demo::{
    describe_coin, describe_point, Coin, find_first_even, score_grade,
};

fn main() {
    println!("=== Pattern Matching Demo ===\n");

    println!("-- match on enum (Coin) --");
    for coin in [Coin::Penny, Coin::Nickel, Coin::Dime, Coin::Quarter] {
        println!("  {:?} → {} cents", coin, describe_coin(&coin));
    }

    println!("\n-- match with guard on score --");
    for &score in &[95, 85, 75, 65, 45] {
        println!("  score {score} → {}", score_grade(score));
    }

    println!("\n-- tuple destructuring in match --");
    for &(x, y) in &[(0, 0), (1, 0), (0, 1), (3, 4)] {
        println!("  ({x}, {y}) → {}", describe_point(x, y));
    }

    println!("\n-- if let on Option --");
    let values = vec![1, 4, 7, 8, 11];
    match find_first_even(&values) {
        Some(v) => println!("  First even: {v}"),
        None    => println!("  No even number found"),
    }
}
