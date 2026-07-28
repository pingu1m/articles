// Ownership in Five Minutes
//
// Rust's ownership system guarantees memory safety at compile time—no garbage
// collector required. Every value has exactly one owner; when the owner goes
// out of scope the value is dropped.

fn main() {
    // ── 1. Move semantics ──────────────────────────────────────────────
    // Assigning a heap-allocated String moves ownership.
    let s1 = String::from("hello");
    let s2 = s1; // s1 is *moved* into s2
    // println!("{s1}"); // ← would NOT compile: s1 is no longer valid
    println!("s2 after move: {s2}");

    // ── 2. Clone: explicit deep copy ──────────────────────────────────
    let s3 = s2.clone();
    println!("s2 still valid: {s2}");
    println!("s3 is a clone:  {s3}");

    // ── 3. Shared (immutable) references: &T ──────────────────────────
    let length = calculate_length(&s3);
    println!("\"{s3}\" has {length} chars");

    // ── 4. Mutable references: &mut T ─────────────────────────────────
    // Only ONE mutable reference at a time—prevents data races.
    let mut scores = vec![10, 20, 30];
    push_score(&mut scores, 40);
    println!("scores after push: {scores:?}");

    // ── 5. Scope-based drop ───────────────────────────────────────────
    {
        let _temp = String::from("I vanish at the closing brace");
        // _temp is dropped here when the block ends
    }
    // _temp is no longer accessible here
    println!("_temp has been dropped");
}

/// Borrows a string slice without taking ownership.
fn calculate_length(s: &str) -> usize {
    s.len()
}

/// Takes a mutable reference to a Vec and pushes a new element.
fn push_score(scores: &mut Vec<i32>, value: i32) {
    scores.push(value);
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_and_clone() {
        let a = String::from("ownership");
        let b = a; // move
        // a is no longer usable here
        assert_eq!(b, "ownership");

        let c = b.clone();
        assert_eq!(b, c, "clone produces an equal but independent copy");
    }

    #[test]
    fn shared_reference_does_not_consume() {
        let s = String::from("borrow me");
        let len = calculate_length(&s);
        // s is still valid after the shared borrow
        assert_eq!(len, 9);
        assert_eq!(s, "borrow me");
    }

    #[test]
    fn mutable_reference_modifies_in_place() {
        let mut v = vec![1, 2, 3];
        push_score(&mut v, 4);
        assert_eq!(v, vec![1, 2, 3, 4]);
    }

    #[test]
    fn scope_based_drop() {
        let outer = String::from("I survive");
        {
            let _inner = String::from("I'm dropped");
            // _inner is valid here
            assert_eq!(_inner, "I'm dropped");
        }
        // _inner is dropped; outer is still alive
        assert_eq!(outer, "I survive");
    }

    #[test]
    fn copy_types_are_not_moved() {
        // Primitives implement Copy—assignment duplicates the bits.
        let x = 42;
        let y = x;
        assert_eq!(x, y, "integers are Copy, so both remain valid");
    }
}
