/// Demonstrates immutable/mutable bindings, type inference,
/// shadowing, and basic scalar/compound types in Rust.
fn main() {
    // --- Immutable by default ---
    let x = 42; // type inferred as i32
    println!("x = {x}");

    // --- Mutable binding ---
    let mut counter = 0;
    counter += 1;
    println!("counter = {counter}");

    // --- Shadowing: reuse a name with a new type ---
    let greeting = "hello, world"; // &str
    let greeting = greeting.len(); // now usize — same name, different type
    println!("greeting length = {greeting}");

    // --- Explicit type annotation ---
    let pi: f64 = 3.141592653589793;
    println!("pi ≈ {pi}");

    // --- Tuple destructuring ---
    let point: (f64, f64, f64) = (1.0, 2.5, -3.0);
    let (px, py, pz) = point;
    println!("point = ({px}, {py}, {pz})");

    // --- Array with explicit type annotation ---
    let rgb: [u8; 3] = [255, 128, 0];
    println!("rgb = [{}, {}, {}]", rgb[0], rgb[1], rgb[2]);

    // --- Boolean and char ---
    let is_rust_fun: bool = true;
    let emoji: char = '🦀';
    println!("{emoji} Rust is fun? {is_rust_fun}");
}

// ---------------------------------------------------------------------------
// Unit tests — each assertion mirrors one concept from main()
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    #[test]
    fn immutable_binding_and_type_inference() {
        let x = 42;
        assert_eq!(x, 42_i32);
    }

    #[test]
    fn mutable_binding() {
        let mut counter = 0;
        counter += 1;
        assert_eq!(counter, 1);
    }

    #[test]
    fn shadowing_changes_type() {
        let greeting = "hello, world";
        let greeting = greeting.len();
        assert_eq!(greeting, 12_usize);
    }

    #[test]
    fn explicit_float_annotation() {
        let pi: f64 = 3.141592653589793;
        assert!((pi - std::f64::consts::PI).abs() < f64::EPSILON);
    }

    #[test]
    fn tuple_destructuring() {
        let point: (f64, f64, f64) = (1.0, 2.5, -3.0);
        let (px, py, pz) = point;
        assert_eq!(px, 1.0);
        assert_eq!(py, 2.5);
        assert_eq!(pz, -3.0);
    }

    #[test]
    fn array_with_type_annotation() {
        let rgb: [u8; 3] = [255, 128, 0];
        assert_eq!(rgb[0], 255);
        assert_eq!(rgb[1], 128);
        assert_eq!(rgb[2], 0);
    }

    #[test]
    fn bool_and_char_types() {
        let is_rust_fun: bool = true;
        let emoji: char = '🦀';
        assert!(is_rust_fun);
        assert_eq!(emoji, '🦀');
    }
}
