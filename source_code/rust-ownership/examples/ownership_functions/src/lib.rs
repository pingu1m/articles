//! # Ownership and Functions: Passing and Returning Values
//!
//! This example demonstrates how Rust's ownership rules interact with
//! function calls.  When you pass a heap-allocated value (like `String`)
//! to a function, ownership **moves** into that function.  The caller
//! can no longer use the value — unless the function explicitly hands
//! ownership back via its return value.
//!
//! We explore three patterns:
//!
//! 1. **`takes_ownership`** — consumes a `String` and does not return it.
//! 2. **`gives_back`** — creates a new `String` and returns ownership to
//!    the caller.
//! 3. **`takes_and_gives_back`** — accepts a `String`, processes it, and
//!    returns it so the caller retains ownership.

/// Consumes the `String` passed in.  After this call the caller's
/// binding is no longer valid because ownership has moved.
///
/// The function returns the length of the string so the caller still
/// gets useful information even though the `String` itself is dropped
/// at the end of this scope.
pub fn takes_ownership(s: String) -> usize {
    println!("takes_ownership received: \"{}\" (len = {})", s, s.len());
    // `s` is valid here — we own it.
    let len = s.len();
    // `s` goes out of scope and `drop` is called.  The heap memory is freed.
    len
}

/// Creates a brand-new `String` on the heap and **gives** ownership to
/// the caller.
pub fn gives_back() -> String {
    let s = String::from("hello from gives_back");
    // Returning `s` moves ownership to the calling function.
    s
}

/// Takes ownership of a `String`, appends to it, and then returns it
/// so the caller can keep using the (now modified) value.
///
/// This "round-trip" pattern is common before you learn about
/// *references and borrowing*, which let you avoid moving altogether.
pub fn takes_and_gives_back(mut s: String) -> String {
    s.push_str(" — and back!");
    // Ownership of the modified `String` moves to the caller.
    s
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_takes_ownership_returns_length() {
        let s = String::from("hello");
        let len = takes_ownership(s);
        assert_eq!(len, 5);

        // After the call above, `s` has been *moved* into `takes_ownership`.
        // Uncommenting the next line would cause a compile error:
        //
        //   println!("{}", s);
        //          ^^^^^^^^ error[E0382]: borrow of moved value: `s`
        //
        // This is Rust's ownership system preventing use-after-move bugs
        // at compile time!
    }

    #[test]
    fn test_gives_back_creates_string() {
        let s = gives_back();
        // We now own the `String` that was created inside `gives_back`.
        assert_eq!(s, "hello from gives_back");
    }

    #[test]
    fn test_takes_and_gives_back_round_trip() {
        let original = String::from("ownership");
        // Move `original` into the function and receive a (modified) String back.
        let returned = takes_and_gives_back(original);

        // `returned` contains the original content plus the suffix.
        assert_eq!(returned, "ownership — and back!");

        // Again, `original` is no longer valid here because it was moved.
        // Uncommenting the following would fail to compile:
        //
        //   assert_eq!(original, "ownership");
        //              ^^^^^^^^ error[E0382]: borrow of moved value: `original`
    }

    #[test]
    fn test_takes_and_gives_back_preserves_content() {
        // Demonstrate with a longer string to make sure nothing is truncated.
        let input = String::from("Rust ownership is powerful");
        let output = takes_and_gives_back(input);
        assert!(output.starts_with("Rust ownership is powerful"));
        assert!(output.ends_with(" — and back!"));
    }

    #[test]
    fn test_chaining_gives_back_into_takes_ownership() {
        // We can chain: create a String, immediately consume it.
        let len = takes_ownership(gives_back());
        // "hello from gives_back" has 21 characters.
        assert_eq!(len, 21);
    }
}
