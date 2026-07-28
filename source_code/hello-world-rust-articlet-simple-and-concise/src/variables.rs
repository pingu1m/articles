/// Demonstrates immutable bindings, mutable bindings, shadowing,
/// and explicit type annotations — the four patterns you will use daily.
pub fn run() {
    // Immutable by default — this cannot be reassigned.
    let language = "Rust";
    println!("Language: {language}");

    // Mutable binding — opt-in with `mut`.
    let mut counter: i32 = 0;
    counter += 1;
    println!("Counter after increment: {counter}");

    // Shadowing — reuses the name but creates a *new* binding.
    let x = 5;
    let x = x * 2; // shadows the previous `x`
    println!("Shadowed x: {x}");

    // Explicit type annotation.
    let pi: f64 = 3.141592653589793;
    println!("Pi: {pi}");

    // A boolean for good measure.
    let is_fast: bool = true;
    println!("Is Rust fast? {is_fast}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_does_not_panic() {
        run(); // succeeds if no panic occurs
    }

    #[test]
    fn shadowing_produces_expected_value() {
        let x = 5;
        let x = x * 2;
        assert_eq!(x, 10);
    }

    #[test]
    fn mutable_binding_works() {
        let mut counter: i32 = 0;
        counter += 1;
        assert_eq!(counter, 1);
    }
}
