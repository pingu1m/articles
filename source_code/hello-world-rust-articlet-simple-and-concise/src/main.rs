mod greeter;
mod input;
mod variables;

fn main() {
    // Quick demo of variables and types.
    println!("=== Variables Demo ===");
    variables::run();
    println!();

    // Classic Hello, World!
    println!("Hello, world!");
    println!("Rust says: {}", "welcome aboard!");
    println!();

    // Interactive greeter with retry loop.
    println!("=== Greeter CLI ===");
    loop {
        let name = input::read_name();

        if name.is_empty() {
            println!("Name cannot be empty. Please try again.");
            continue;
        }

        println!("{}", greeter::greet(&name));
        break;
    }
}
