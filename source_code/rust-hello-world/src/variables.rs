/// Demonstrates immutable bindings, mutable bindings, type annotations, and shadowing.
pub fn run_variables_demo() {
    // Immutable by default — reassignment won't compile
    let language = "Rust";
    let year: i32 = 2015;
    let is_fast = true;
    println!("{language} was released in {year}, fast = {is_fast}");

    // Mutable binding — opt-in with `mut`
    let mut counter = 0;
    println!("counter before: {counter}");
    counter += 1;
    println!("counter after:  {counter}");

    // Shadowing: reusing a name with a new `let`, even changing the type
    let value = 10;
    let value = value * 2;        // shadow with a new i32
    let value = format!("{value}"); // shadow with a String
    println!("shadowed value: {value}");

    // The following line would NOT compile — uncomment to see the error:
    // language = "Go"; // error[E0384]: cannot assign twice to immutable variable
}

/// Returns the shadowed value so tests can verify behavior.
pub fn shadowed_value() -> String {
    let value = 10;
    let value = value * 2;
    let value = format!("{value}");
    value
}

/// Returns the counter after mutation.
pub fn mutated_counter() -> i32 {
    let mut counter = 0;
    counter += 1;
    counter
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shadowed_value() {
        assert_eq!(shadowed_value(), "20");
    }

    #[test]
    fn test_mutated_counter() {
        assert_eq!(mutated_counter(), 1);
    }
}
