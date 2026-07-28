//! # Ownership Basics
//!
//! This crate demonstrates the three fundamental ownership rules in Rust:
//!
//! 1. **Each value has exactly one owner.**
//! 2. **There can only be one owner at a time.**
//! 3. **When the owner goes out of scope, the value is dropped.**
//!
//! Understanding these rules is the key to writing safe, efficient Rust code
//! without a garbage collector.

/// Creates a new heap-allocated `String` and returns it.
///
/// This function *owns* the `String` while it exists inside the function body.
/// Returning it **moves** ownership to the caller — no copy, no clone, just a
/// transfer of responsibility.
pub fn create_greeting(name: &str) -> String {
    // `greeting` is the sole owner of this heap-allocated String.
    let greeting = format!("Hello, {}!", name);
    // Ownership is moved to the caller via the return value.
    greeting
}

/// Demonstrates that ownership is transferred (moved) and the original
/// binding can no longer be used.
///
/// Returns the length of the string *after* the move so callers can
/// verify the value was still accessible through the new owner.
pub fn demonstrate_move() -> usize {
    // Rule 1: `original` is the one and only owner of this String.
    let original = String::from("Rust ownership");

    // Rule 2: Ownership moves to `new_owner`. After this line,
    //         `original` is no longer valid — the compiler enforces this.
    let new_owner = original;
    // Uncommenting the next line would cause a compile-time error:
    // println!("{}", original); // ERROR: value used after move

    // `new_owner` is still perfectly usable.
    new_owner.len()
    // Rule 3: `new_owner` goes out of scope here and the String is dropped.
}

/// Shows scope-based drop by returning a flag indicating the value was
/// accessible throughout its owning scope.
pub fn demonstrate_scope_drop() -> bool {
    let accessible: bool;

    {
        // `scoped_string` owns this String inside the inner block.
        let scoped_string = String::from("I'm scoped!");
        // The value is fully accessible within its scope.
        accessible = !scoped_string.is_empty();
        // `scoped_string` is dropped here when the inner scope ends (Rule 3).
    }

    // `scoped_string` no longer exists — Rust freed the memory automatically.
    // We can only rely on the `accessible` bool we captured earlier.
    accessible
}

/// A simple `main`-style entry point you can call to see ownership in action.
pub fn run() {
    // `greeting` owns the String returned by `create_greeting`.
    let greeting = create_greeting("Rustacean");
    println!("{greeting}");

    // Ownership moves into `moved_greeting`; `greeting` is now invalid.
    let moved_greeting = greeting;
    println!("Moved greeting: {moved_greeting}");
    // `moved_greeting` is dropped at the end of this function (Rule 3).
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    /// Rule 1 & 3: A String is accessible within its owner's scope and its
    /// value is exactly what we expect.
    #[test]
    fn string_accessible_within_scope() {
        let s = String::from("hello ownership");
        // The owner can read and use the value freely.
        assert_eq!(s, "hello ownership");
        assert_eq!(s.len(), 15);
        // `s` is dropped at the end of this test — no leak, no double-free.
    }

    /// `create_greeting` transfers ownership of a new String to the caller.
    #[test]
    fn create_greeting_returns_owned_string() {
        let greeting = create_greeting("World");
        assert_eq!(greeting, "Hello, World!");
    }

    /// Rule 2: After a move, the new owner holds the same value and the
    /// original is no longer usable (enforced at compile time).
    #[test]
    fn move_transfers_ownership() {
        let len = demonstrate_move();
        // "Rust ownership" has 14 characters.
        assert_eq!(len, 14);
    }

    /// Rule 3: Values are dropped when their owning scope ends, but any
    /// data we extracted before the drop remains valid.
    #[test]
    fn scope_drop_frees_value() {
        assert!(demonstrate_scope_drop());
    }

    /// Demonstrates that cloning creates a *separate* owner so both
    /// bindings remain valid — each owns its own copy.
    #[test]
    fn clone_creates_independent_owner() {
        let a = String::from("independent");
        let b = a.clone(); // deep copy — `a` is still valid

        assert_eq!(a, b);
        // They are equal in value but are two distinct heap allocations.
        assert_eq!(a, "independent");
        assert_eq!(b, "independent");
    }
}
