/// Immutable borrow: reads the string without taking ownership.
pub fn calculate_length(s: &String) -> usize {
    s.len()
}

/// Mutable borrow: modifies the string in place.
pub fn append_greeting(s: &mut String) {
    s.push_str(", world!");
}

/// Demonstrates immutable and mutable borrows.
pub fn run() -> (usize, String) {
    let mut greeting = String::from("hello");

    // Immutable borrow — we can read but not modify
    let len = calculate_length(&greeting);
    println!("'{greeting}' has {len} bytes");

    // Mutable borrow — we can modify the original
    append_greeting(&mut greeting);
    println!("after append: {greeting}");

    // Rust prevents simultaneous mutable + immutable borrows.
    // Uncommenting the block below would cause:
    // error[E0502]: cannot borrow `greeting` as mutable because it is also
    //               borrowed as immutable
    //
    // let r = &greeting;
    // append_greeting(&mut greeting);
    // println!("{r}");

    (len, greeting)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_length() {
        let s = String::from("rust");
        assert_eq!(calculate_length(&s), 4);
        // s is still usable after an immutable borrow
        assert_eq!(s, "rust");
    }

    #[test]
    fn test_append_greeting() {
        let mut s = String::from("hello");
        append_greeting(&mut s);
        assert_eq!(s, "hello, world!");
    }

    #[test]
    fn test_run_returns_expected() {
        let (len, greeting) = run();
        assert_eq!(len, 5);
        assert_eq!(greeting, "hello, world!");
    }
}
