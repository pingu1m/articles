//! Entry point for the `functions_and_return_values` example crate.
//!
//! Run with:  `cargo run -p functions_and_return_values`

mod functions_and_return_values;

use functions_and_return_values::{celsius_to_fahrenheit, convert_and_describe};

fn main() {
    // A representative sample of temperatures to convert.
    let temperatures_celsius: [f64; 5] = [0.0, 100.0, -40.0, 37.0, 20.0];

    println!("=== Celsius → Fahrenheit conversions ===\n");

    // Iterate over the array and print each conversion using the module
    // functions.  `celsius_to_fahrenheit` uses implicit return;
    // `convert_and_describe` demonstrates function composition.
    for &c in &temperatures_celsius {
        let f = celsius_to_fahrenheit(c);
        println!("  {:.1} °C  →  {:.1} °F", c, f);
    }

    println!("\n=== With descriptions (function composition) ===\n");

    for &c in &temperatures_celsius {
        println!("  {}", convert_and_describe(c));
    }
}
