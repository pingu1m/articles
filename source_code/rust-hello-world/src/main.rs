mod variables;
mod greeting;
mod ownership;

fn main() {
    println!("=== Hello, world! ===\n");

    println!("--- Variables Demo ---");
    variables::run_variables_demo();

    println!("\n--- Greeting Demo ---");
    greeting::run_greeting_demo();

    println!("\n--- Ownership Demo ---");
    ownership::run_ownership_demo();
}
