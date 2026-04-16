/// Takes ownership of a String — the caller can no longer use it.
fn consume(s: String) -> usize {
    println!("consumed: {s}");
    s.len()
}

/// Demonstrates move semantics, Clone, and Copy.
pub fn run() -> (usize, String, i32) {
    let original = String::from("hello");

    // Clone creates a deep copy so we keep a usable version
    let cloned = original.clone();

    // `original` is moved into `consume` — ownership transfers
    let len = consume(original);

    // Uncommenting the next line would cause:
    // error[E0382]: borrow of moved value: `original`
    // println!("{original}");

    // `cloned` is still valid because it is an independent copy
    println!("clone is still alive: {cloned}");

    // Integers implement Copy — assignment copies the bits, no move
    let a: i32 = 42;
    let b = a;
    println!("a = {a}, b = {b}"); // both are valid

    (len, cloned, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clone_survives_move() {
        let (len, cloned, b) = run();
        assert_eq!(len, 5);
        assert_eq!(cloned, "hello");
        assert_eq!(b, 42);
    }
}
