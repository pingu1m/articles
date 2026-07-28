// ---------------------------------------------------------------------------
// Immutable and mutable references – the "many readers OR one writer" rule
// ---------------------------------------------------------------------------

/// Reads the contents of `s` without taking ownership.
///
/// Because we only need to *look* at the `String`, an immutable reference
/// (`&String`) is sufficient. The caller keeps ownership and can continue
/// using the value after this function returns.
pub fn print_length(s: &String) -> usize {
    // We can read from `s` but we cannot modify it.
    println!("'{}' has {} bytes", s, s.len());
    s.len()
}

/// Appends `suffix` to the string *in place*.
///
/// A mutable reference (`&mut String`) lets us modify the borrowed value.
/// While this reference exists, **no other** reference (mutable or immutable)
/// to the same `String` is allowed — this is the "one writer" rule.
pub fn append_greeting(s: &mut String, suffix: &str) {
    s.push_str(suffix);
}

/// Demonstrates that multiple immutable borrows can coexist.
///
/// Rust allows any number of `&T` references to the same value at the same
/// time because none of them can mutate the data.
pub fn multiple_readers(s: &String) -> (usize, bool) {
    let len = s.len();
    let is_empty = s.is_empty();
    // Both `len` and `is_empty` read from the same shared reference — fine!
    (len, is_empty)
}

// ---------------------------------------------------------------------------
// ⚠️  What the compiler *won't* allow (uncomment to see the error):
//
// ```compile_fail
// fn simultaneous_mut_and_immut() {
//     let mut data = String::from("hello");
//
//     let r1 = &data;          // immutable borrow
//     let r2 = &mut data;      // mutable borrow — ERROR!
//
//     // Using both references at the same time violates the rule:
//     // "many readers OR one writer, never both."
//     println!("{} {}", r1, r2);
// }
// ```
//
// The compiler error would be:
//   "cannot borrow `data` as mutable because it is also borrowed as immutable"
// ---------------------------------------------------------------------------

// ===========================================================================
// Tests
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    // ---- Immutable borrow tests -------------------------------------------

    #[test]
    fn immutable_borrow_does_not_modify() {
        let original = String::from("Rust");

        // Borrow immutably — the value should remain unchanged afterwards.
        let len = print_length(&original);

        assert_eq!(len, 4);
        assert_eq!(original, "Rust"); // still owned, still intact
    }

    #[test]
    fn multiple_immutable_borrows_coexist() {
        let data = String::from("hello, world");

        // Two immutable borrows alive at the same time — perfectly fine.
        let r1 = &data;
        let r2 = &data;

        assert_eq!(r1, r2);
        assert_eq!(data, "hello, world"); // original still usable
    }

    #[test]
    fn multiple_readers_returns_correct_info() {
        let data = String::from("borrowing");
        let (len, is_empty) = multiple_readers(&data);

        assert_eq!(len, 9);
        assert!(!is_empty);
    }

    #[test]
    fn multiple_readers_on_empty_string() {
        let data = String::new();
        let (len, is_empty) = multiple_readers(&data);

        assert_eq!(len, 0);
        assert!(is_empty);
    }

    // ---- Mutable borrow tests ---------------------------------------------

    #[test]
    fn mutable_borrow_modifies_in_place() {
        let mut greeting = String::from("Hello");

        // Pass a mutable reference so the function can modify the value.
        append_greeting(&mut greeting, ", world!");

        assert_eq!(greeting, "Hello, world!");
    }

    #[test]
    fn mutable_borrow_then_immutable_borrow_sequential() {
        let mut msg = String::from("Good");

        // Mutable borrow scope.
        append_greeting(&mut msg, " morning");
        // The mutable borrow has ended (temporary), so an immutable borrow
        // is allowed now.
        let len = print_length(&msg);

        assert_eq!(len, 12);
        assert_eq!(msg, "Good morning");
    }

    #[test]
    fn successive_mutable_borrows() {
        let mut buf = String::from("a");

        // Each mutable borrow ends before the next one begins — no overlap.
        append_greeting(&mut buf, "b");
        append_greeting(&mut buf, "c");

        assert_eq!(buf, "abc");
    }

    // ---- Demonstrating the "one writer" rule at compile time ---------------
    // The test below uses `compile_fail` doc-tests aren't available here,
    // but we leave a commented-out block so readers understand the rule.

    // Uncomment the body to see the compiler reject it:
    //
    // #[test]
    // fn simultaneous_mut_and_immut_fails() {
    //     let mut data = String::from("hello");
    //     let r1 = &data;          // immutable borrow starts
    //     let r2 = &mut data;      // ❌ mutable borrow while immutable exists
    //     println!("{} {}", r1, r2);
    // }
}
