/// Demonstrates Rust variables: immutable bindings, `mut`, shadowing, and type annotations.
fn main() {
    // Immutable by default — reassignment would cause a compile error.
    let language: &str = "Rust";
    println!("Learning {language}!");

    // `mut` opts into mutability for a binding.
    let mut counter: i32 = 0;
    counter += 1;
    counter += 1;
    println!("Counter after two increments: {counter}");

    // Shadowing lets you reuse a name *and* change the type.
    let value = "42"; // &str
    let value: i32 = value.parse().expect("not a number"); // now i32
    let value = value * 2; // still i32, but a new immutable binding
    println!("Shadowed value (42 * 2): {value}");

    // Explicit type annotation on a numeric literal.
    let big_number: u64 = 1_000_000;
    println!("One million: {big_number}");
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    #[test]
    fn immutable_binding() {
        let language: &str = "Rust";
        assert_eq!(language, "Rust");
    }

    #[test]
    fn mutable_counter() {
        let mut counter: i32 = 0;
        counter += 1;
        counter += 1;
        assert_eq!(counter, 2);
    }

    #[test]
    fn shadowing_changes_type_and_value() {
        let value = "42";
        assert_eq!(value, "42");

        let value: i32 = value.parse().expect("not a number");
        assert_eq!(value, 42);

        let value = value * 2;
        assert_eq!(value, 84);
    }

    #[test]
    fn type_annotation_u64() {
        let big_number: u64 = 1_000_000;
        assert_eq!(big_number, 1_000_000u64);
    }
}
