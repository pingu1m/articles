//! # Move Semantics: What Happens When You Assign
//!
//! This example demonstrates two fundamental Rust ownership concepts:
//!
//! 1. **Move semantics** – heap-owning types like `String` are *moved* on
//!    assignment.  The original binding becomes invalid and any subsequent use
//!    is a compile-time error.
//!
//! 2. **Copy semantics** – simple scalar types like `i32` implement the `Copy`
//!    trait, so assignment creates an independent bitwise copy.  Both bindings
//!    remain fully usable.

/// Demonstrates move semantics with `String`.
///
/// After `let s2 = s1;`, ownership of the heap-allocated string data transfers
/// from `s1` to `s2`.  Using `s1` after this point would cause:
///
/// ```compile_fail
/// let s1 = String::from("hello");
/// let s2 = s1;
/// // ERROR: borrow of moved value: `s1`
/// println!("{s1}");
/// ```
///
/// This function returns `s2` so callers (and tests) can verify it holds the
/// expected value.
pub fn demonstrate_string_move() -> String {
    let s1 = String::from("hello");

    // Ownership of the String's heap data moves from s1 → s2.
    let s2 = s1;

    // At this point `s1` is no longer valid.  Uncommenting the line below
    // would produce a compile-time error:
    //
    //   println!("{s1}");  // ERROR: value borrowed here after move

    // s2 is the sole owner; return it so the caller can inspect the value.
    s2
}

/// Demonstrates copy semantics with `i32`.
///
/// Because `i32` implements `Copy`, assignment copies the bits into a new
/// binding.  Both `x` and `y` remain independently usable.
///
/// Returns `(x, y)` so callers can verify both values.
pub fn demonstrate_i32_copy() -> (i32, i32) {
    let x: i32 = 42;

    // `i32` is `Copy`, so this is a bitwise copy — not a move.
    let y = x;

    // Both `x` and `y` are perfectly valid here.
    // We can even mutate a copy without affecting the original:
    //   let mut z = x;  // another independent copy
    //   z += 1;         // x is still 42

    (x, y)
}

/// Shows that `Clone` can be used to *explicitly* duplicate heap-owning types,
/// keeping the original binding valid.
pub fn demonstrate_explicit_clone() -> (String, String) {
    let s1 = String::from("world");

    // `.clone()` performs a deep copy of the heap data.
    let s2 = s1.clone();

    // Unlike a move, `s1` is still valid after `.clone()`.
    // Both strings are independent owners of their own heap buffers.
    (s1, s2)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_move_transfers_value() {
        // After the move inside `demonstrate_string_move`, s2 must hold the
        // original value that s1 was initialised with.
        let s2 = demonstrate_string_move();
        assert_eq!(s2, "hello");
    }

    #[test]
    fn i32_copy_keeps_both_values() {
        // Because i32 is Copy, both x and y should be accessible and equal.
        let (x, y) = demonstrate_i32_copy();
        assert_eq!(x, 42);
        assert_eq!(y, 42);
        // They are equal in value but are independent stack slots.
    }

    #[test]
    fn clone_produces_two_independent_strings() {
        let (s1, s2) = demonstrate_explicit_clone();

        // Both strings hold the same textual content…
        assert_eq!(s1, "world");
        assert_eq!(s2, "world");

        // …but they are distinct heap allocations (different pointers).
        assert_ne!(s1.as_ptr(), s2.as_ptr());
    }

    /// This doc-test-style compile_fail example is already embedded in the
    /// doc comment of `demonstrate_string_move`.  Here we add an extra
    /// runtime sanity check: moving a String into a function also
    /// invalidates the caller's binding.
    #[test]
    fn move_into_function_invalidates_caller() {
        fn consume(s: String) -> usize {
            s.len()
        }

        let s = String::from("rust");
        let len = consume(s);

        // `s` has been moved into `consume`; using it here would fail to
        // compile.  We verify the function received the correct data:
        assert_eq!(len, 4);
    }
}
