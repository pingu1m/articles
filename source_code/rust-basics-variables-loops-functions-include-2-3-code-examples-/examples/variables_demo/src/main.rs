//! # Variables Demo
//!
//! Demonstrates the four core variable concepts in Rust:
//!
//! 1. **Immutable bindings** — the default; the compiler prevents reassignment.
//! 2. **Mutable bindings** — opt-in with `mut`; allows reassignment.
//! 3. **Constants** — compile-time values, always immutable, must be typed.
//! 4. **Shadowing** — re-declaring a name in the same scope (or an inner scope)
//!    to produce a new binding, optionally with a different type.

// A constant lives for the entire program lifetime and is inlined by the
// compiler wherever it is used.  Constants must have an explicit type.
const MAX_POINTS: u32 = 100_000;

fn main() {
    // -------------------------------------------------------------------------
    // 1. Immutable binding (the default)
    // -------------------------------------------------------------------------
    let greeting = "hello";
    println!("greeting = {greeting}");

    // Attempting to reassign an immutable binding is a *compile-time* error:
    //
    //   greeting = "world";
    //   ^^^^^^^^^^^^^^^^^^ error[E0384]: cannot assign twice to immutable variable
    //
    // Uncomment the line above to see the compiler message.

    // -------------------------------------------------------------------------
    // 2. Mutable binding
    // -------------------------------------------------------------------------
    let mut score = 0_u32;
    println!("score before  = {score}");
    score += 42;
    println!("score after   = {score}");

    // -------------------------------------------------------------------------
    // 3. Constant
    // -------------------------------------------------------------------------
    println!("MAX_POINTS    = {MAX_POINTS}");

    // -------------------------------------------------------------------------
    // 4. Shadowing — same name, brand-new binding
    // -------------------------------------------------------------------------

    // First binding: the raw input as a string slice.
    let word = "hello";
    println!("word (str)    = {word}");

    // Shadow it with a usize — the type changes entirely.
    // The original `word` binding is no longer accessible after this point.
    let word = word.len();
    println!("word (len)    = {word}");

    // Shadowing can also be used to apply a transformation and keep the name:
    let doubled = 3;
    let doubled = doubled * 2; // new immutable binding, same name
    println!("doubled       = {doubled}");
}

// =============================================================================
// Tests
// =============================================================================
#[cfg(test)]
mod tests {
    use super::MAX_POINTS;

    /// Verify the constant has the expected compile-time value.
    #[test]
    fn constant_value() {
        assert_eq!(MAX_POINTS, 100_000);
    }

    /// Verify that a mutable variable can be modified.
    #[test]
    fn mutable_variable_can_change() {
        let mut score: u32 = 0;
        score += 42;
        assert_eq!(score, 42);
        score += 8;
        assert_eq!(score, 50);
    }

    /// Verify shadowing: the shadowed binding holds the new value/type.
    #[test]
    fn shadowing_changes_value_and_type() {
        // Start with a &str
        let word = "hello";
        assert_eq!(word.len(), 5); // still a &str here

        // Shadow with usize (the length)
        let word = word.len();
        assert_eq!(word, 5_usize); // now a usize
    }

    /// Verify that shadowing can transform a value while keeping the binding
    /// immutable (the doubled example from main).
    #[test]
    fn shadowing_doubles_value() {
        let doubled = 3;
        let doubled = doubled * 2;
        assert_eq!(doubled, 6);
    }
}
