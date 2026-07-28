//! # Clone: When You Really Need a Deep Copy
//!
//! In Rust, assignment of heap-allocated types like `String` *moves* the value
//! by default — the original binding becomes invalid.  When you truly need an
//! independent copy that you can use side-by-side with the original, reach for
//! `.clone()`.
//!
//! This example shows:
//! 1. How `.clone()` produces an independent deep copy of a `String`.
//! 2. That mutating the clone leaves the original completely unaffected.
//! 3. A helper function that deliberately clones its input so the caller
//!    retains ownership.

/// Clones the provided `String`, appends a greeting suffix to the **clone**,
/// and returns both the original (unchanged) and the modified clone.
///
/// Because we take `original` by *reference*, the caller keeps ownership.
/// Inside the function we call `.clone()` to get our own independent copy.
pub fn clone_and_greet(original: &String) -> (String, String) {
    // --- Explicit deep copy ------------------------------------------------
    // `.clone()` allocates a brand-new heap buffer with the same contents.
    let mut cloned = original.clone();

    // Mutate only the clone — the original is behind a shared reference and
    // cannot be changed here even if we wanted to.
    cloned.push_str(", welcome!");

    // Return both so the caller can inspect them.
    (original.clone(), cloned)
}

/// Demonstrates cloning a `Vec<String>` — every element is deep-copied.
pub fn clone_string_vec(src: &[String]) -> Vec<String> {
    // `to_vec()` is sugar for cloning each element into a new `Vec`.
    // We could also write `src.iter().cloned().collect()`.
    src.to_vec()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clone_produces_equal_but_independent_string() {
        let original = String::from("hello");
        let mut cloned = original.clone();

        // Right after cloning, both values are equal.
        assert_eq!(original, cloned);

        // Mutate the clone — push some extra text.
        cloned.push_str(" world");

        // The original must be completely unaffected.
        assert_eq!(original, "hello");
        assert_eq!(cloned, "hello world");

        // They are *not* the same allocation (different pointers).
        assert_ne!(original.as_ptr(), cloned.as_ptr());
    }

    #[test]
    fn clone_and_greet_keeps_original_intact() {
        let name = String::from("Alice");
        let (returned_original, greeting) = clone_and_greet(&name);

        // The value that came back as "original" still matches our local.
        assert_eq!(returned_original, "Alice");

        // The greeting is the modified clone.
        assert_eq!(greeting, "Alice, welcome!");

        // Our local `name` was never moved — we can still use it.
        assert_eq!(name, "Alice");
    }

    #[test]
    fn clone_vec_of_strings_is_independent() {
        let fruits: Vec<String> = vec![
            String::from("apple"),
            String::from("banana"),
            String::from("cherry"),
        ];

        let mut basket = clone_string_vec(&fruits);

        // Both collections start out equal.
        assert_eq!(fruits, basket);

        // Mutate the cloned vec — remove the last element.
        basket.pop();
        basket[0] = String::from("avocado");

        // The original vec is untouched.
        assert_eq!(fruits.len(), 3);
        assert_eq!(fruits[0], "apple");

        // The basket reflects our mutations.
        assert_eq!(basket.len(), 2);
        assert_eq!(basket[0], "avocado");
    }

    #[test]
    fn clone_numeric_types_behaves_like_copy() {
        // Primitive types implement both `Copy` and `Clone`.
        // Calling `.clone()` on them is valid but redundant — the compiler
        // copies them automatically.  Shown here for completeness.
        let x: i32 = 42;
        let y = x.clone();

        assert_eq!(x, y);
    }
}
