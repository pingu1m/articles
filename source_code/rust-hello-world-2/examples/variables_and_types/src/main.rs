// variables_and_types — Beyond Hello World: Adding Variables and Types
//
// Demonstrates:
//   • Variable declaration with `let`
//   • Immutability by default
//   • Opting into mutability with `let mut`
//   • Explicit type annotations vs. type inference

fn main() {
    // --- Immutable by default ------------------------------------------------
    let name = "Rust"; // type inferred as &str
    let year: u16 = 2015; // explicit type annotation
    println!("Language: {name}, first stable release: {year}");

    // Uncommenting the next line would cause a compile error:
    // year = 2024; // error[E0384]: cannot assign twice to immutable variable

    // --- Mutable variables ---------------------------------------------------
    let mut counter: i32 = 0; // `mut` opts into mutability
    println!("counter before: {counter}");
    counter += 1;
    println!("counter after:  {counter}");

    // --- Type inference in action --------------------------------------------
    let pi = 3.14; // inferred as f64 (Rust's default float type)
    let is_fun = true; // inferred as bool
    println!("pi ≈ {pi}, Rust is fun: {is_fun}");

    // --- Shadowing (re-declaring with `let`) ---------------------------------
    let x = 5;
    let x = x + 1; // shadows the previous `x`
    println!("shadowed x: {x}");
}

// ---------------------------------------------------------------------------
// Unit tests — run with `cargo test -p variables_and_types`
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    #[test]
    fn immutable_variable_holds_value() {
        let name = "Rust";
        assert_eq!(name, "Rust");
    }

    #[test]
    fn explicit_type_annotation() {
        let year: u16 = 2015;
        assert_eq!(year, 2015_u16);
    }

    #[test]
    fn mutable_variable_can_change() {
        let mut counter: i32 = 0;
        counter += 1;
        assert_eq!(counter, 1);
    }

    #[test]
    fn type_inference_defaults() {
        let pi = 3.14; // f64
        let is_fun = true; // bool

        // Verify inferred types via helper functions that accept concrete types.
        fn check_f64(v: f64) -> f64 { v }
        fn check_bool(v: bool) -> bool { v }

        assert!((check_f64(pi) - 3.14).abs() < f64::EPSILON);
        assert!(check_bool(is_fun));
    }

    #[test]
    fn shadowing_creates_new_binding() {
        let x = 5;
        let x = x + 1; // shadow
        assert_eq!(x, 6);
    }
}
