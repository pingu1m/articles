mod variables_and_types;
mod functions_and_control_flow;
mod ownership;
mod borrowing;
mod structs_and_methods;
mod enums_and_matching;
mod error_handling;

fn main() {
    println!("=== Variables, Mutability, and Primitive Types ===");
    variables_and_types::run();

    println!("\n=== Functions and Control Flow ===");
    functions_and_control_flow::run();

    println!("\n=== Ownership ===");
    ownership::run();

    println!("\n=== Borrowing and References ===");
    borrowing::run();

    println!("\n=== Structs and Methods ===");
    structs_and_methods::run();

    println!("\n=== Enums and Pattern Matching ===");
    enums_and_matching::run();

    println!("\n=== Error Handling ===");
    error_handling::run();
}
