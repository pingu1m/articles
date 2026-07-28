fn main() {
    // Immutable binding — the default in Rust
    let language = "Rust";
    println!("Hello from {language}!");

    // Attempting reassignment on an immutable binding won't compile:
    // language = "C++";
    // error[E0384]: cannot assign twice to immutable variable `language`

    // Mutable binding — opt-in with `mut`
    let mut counter: i32 = 0; // explicit type annotation
    for _ in 0..5 {
        counter += 1;
    }
    println!("Counter after loop: {counter}");

    // Type-annotated binding with a float
    let pi: f64 = 3.141_592_653_589_793;
    println!("Approximation of π: {pi}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn counter_reaches_five() {
        let mut counter: i32 = 0;
        for _ in 0..5 {
            counter += 1;
        }
        assert_eq!(counter, 5);
    }

    #[test]
    fn immutable_binding_holds_value() {
        let language = "Rust";
        assert_eq!(language, "Rust");
    }

    #[test]
    fn type_annotated_float() {
        let pi: f64 = 3.141_592_653_589_793;
        assert!((pi - std::f64::consts::PI).abs() < f64::EPSILON);
    }
}
