/// Takes ownership of a String and returns its length.
/// After calling this, the caller can no longer use the original String.
fn take_ownership(s: String) -> usize {
    println!("Took ownership of: \"{s}\"");
    s.len()
}

/// Borrows a String (read-only) and returns its length.
/// The caller retains ownership — the String is still usable afterward.
pub fn borrow_string(s: &String) -> usize {
    println!("Borrowed: \"{s}\"");
    s.len()
}

/// Demonstrates move semantics vs borrowing.
pub fn run_ownership_demo() {
    let original = String::from("hello, ownership");

    // --- Borrowing: original is still valid after the call ---
    let len = borrow_string(&original);
    println!("Length via borrow: {len}");
    println!("Original after borrow: \"{original}\""); // works fine

    // --- Move: ownership transfers into the function ---
    let len = take_ownership(original);
    println!("Length via move: {len}");

    // The next line would NOT compile — uncomment to see the error:
    // println!("{original}"); // error[E0382]: borrow of moved value: `original`
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_borrow_preserves_access() {
        let data = String::from("test data");
        let len = borrow_string(&data);
        assert_eq!(len, 9);
        // data is still accessible after borrowing
        assert_eq!(data, "test data");
    }

    #[test]
    fn test_take_ownership_returns_length() {
        let data = String::from("owned");
        let len = take_ownership(data);
        assert_eq!(len, 5);
        // `data` is no longer accessible here — ownership was moved
    }
}
