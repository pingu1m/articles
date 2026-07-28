//! Entry point for the `pattern_matching` example crate.
//!
//! All educational content lives in the [`pattern_matching`] module
//! (`src/pattern_matching.rs`).  This `main` function exercises each
//! pattern-matching technique to show their behaviour at runtime.

pub mod pattern_matching;

use pattern_matching::{classify_score, Direction, direction_message, is_north, Shape, describe_area};

fn main() {
    // --- 1. match on integers with match guards ------------------------------
    println!("=== match on integers with guards ===\n");

    let scores = [100, 92, 85, 73, 61, 50, -5];
    for &s in &scores {
        println!("  score {:>4} → grade {}", s, classify_score(s));
    }

    // --- 2. match on Direction enum -----------------------------------------
    println!("\n=== match on Direction enum ===\n");

    let directions = [
        Direction::North,
        Direction::South,
        Direction::East,
        Direction::West,
    ];

    for dir in &directions {
        println!("  {:?}: {}", dir, direction_message(dir));
    }

    // --- 3. if let shorthand ------------------------------------------------
    println!("\n=== if let shorthand ===\n");

    for dir in &directions {
        // if let extracts North; all other variants fall to `else`.
        if let Direction::North = dir {
            println!("  {:?} → heading north!", dir);
        } else {
            println!("  {:?} → not north, continuing…", dir);
        }
    }

    // Also use the helper that wraps if let:
    println!("\n  is_north(North) = {}", is_north(&Direction::North));
    println!("  is_north(East)  = {}", is_north(&Direction::East));

    // --- 4. match on Shape enum with data-carrying variants -----------------
    println!("\n=== match on Shape enum ===\n");

    let shapes = vec![
        Shape::Circle(5.0),
        Shape::Rectangle(4.0, 6.0),
    ];

    for shape in &shapes {
        println!("  {}", describe_area(shape));
    }
}
