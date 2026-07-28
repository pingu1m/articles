// main.rs — entry point; pulls in the hello_greeting module

mod hello_greeting;

use hello_greeting::greet;

fn main() {
    // Call greet and print the result to stdout.
    println!("{}", greet("World"));
}
