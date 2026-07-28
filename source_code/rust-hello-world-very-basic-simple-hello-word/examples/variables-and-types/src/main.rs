fn main() {
    // Immutable binding with type inference
    let name = "Rust";

    // Immutable binding with an explicit type annotation
    let year: u16 = 2015;

    // Mutable binding — only `mut` variables can be reassigned
    let mut counter: i32 = 0;
    counter += 1;

    // Shadowing: reuse the same name with a new type or value
    let value = 10; // i32 by default
    let value = value * 2; // still i32, new binding
    let value = format!("{value} units"); // now a String — completely new type

    // Other scalar types
    let pi: f64 = 3.141_592_653;
    let is_awesome: bool = true;
    let letter: char = 'R';

    println!(
        "{name} (since {year}) | counter={counter}, value=\"{value}\", \
         pi={pi:.2}, awesome={is_awesome}, letter={letter}"
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn immutable_bindings() {
        let x = 42;
        let greeting: &str = "hello";
        assert_eq!(x, 42);
        assert_eq!(greeting, "hello");
    }

    #[test]
    fn mutable_binding() {
        let mut count: i32 = 0;
        count += 5;
        count -= 2;
        assert_eq!(count, 3);
    }

    #[test]
    fn shadowing_same_type() {
        let n = 10;
        let n = n + 5; // shadows the previous `n`
        assert_eq!(n, 15);
    }

    #[test]
    fn shadowing_different_type() {
        let data = 100_u32;
        let data = data.to_string(); // shadow with a new type
        assert_eq!(data, "100");
    }

    #[test]
    fn scalar_types() {
        let i: i64 = -9_000_000_000;
        let f: f32 = 2.5;
        let b: bool = false;
        let c: char = '🦀';

        assert_eq!(i, -9_000_000_000_i64);
        assert!((f - 2.5_f32).abs() < f32::EPSILON);
        assert!(!b);
        assert_eq!(c, '🦀');
    }
}
