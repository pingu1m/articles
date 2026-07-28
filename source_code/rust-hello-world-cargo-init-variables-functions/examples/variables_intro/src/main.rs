fn main() {
    // --- Immutable binding (the default) ---
    let language = "Rust";
    println!("Language: {language}");

    // Uncommenting the next line triggers a compile error:
    //   error[E0384]: cannot assign twice to immutable variable `language`
    // language = "Go";

    // --- Mutable binding ---
    let mut counter = 0;
    println!("counter starts at {counter}");

    for _ in 0..5 {
        counter += 1;
    }
    println!("counter after loop: {counter}");

    // --- Explicit type annotation ---
    let max_retries: u32 = 3;
    println!("max_retries (u32): {max_retries}");

    // --- Type inference in action ---
    let pi = 3.14; // inferred as f64
    let is_compiled = true; // inferred as bool
    println!("pi = {pi}, is_compiled = {is_compiled}");
}

// ---------------------------------------------------------------------------
// Unit tests – verify the runtime values that main would print
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    #[test]
    fn immutable_binding_holds_initial_value() {
        let language = "Rust";
        assert_eq!(language, "Rust");
    }

    #[test]
    fn mutable_binding_updates_in_loop() {
        let mut counter = 0;
        for _ in 0..5 {
            counter += 1;
        }
        assert_eq!(counter, 5);
    }

    #[test]
    fn explicit_type_annotation() {
        let max_retries: u32 = 3;
        assert_eq!(max_retries, 3_u32);
        // Confirm the annotated type by assigning to a typed variable
        let _check: u32 = max_retries;
    }

    #[test]
    fn type_inference_defaults() {
        let pi = 3.14;
        let is_compiled = true;

        // f64 is the default float type
        assert!((pi - std::f64::consts::PI).abs() < 0.01);
        assert!(is_compiled);
    }
}
