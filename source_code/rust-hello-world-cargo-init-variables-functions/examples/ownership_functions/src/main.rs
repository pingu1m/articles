// Ownership in Function Parameters
//
// Rust's ownership system determines what happens when you pass a value
// to a function. There are two fundamental strategies:
//   1. Move   – transfer ownership (caller loses access)
//   2. Borrow – lend a reference (caller keeps ownership)

/// Takes ownership of the `String`. The caller can no longer use it.
fn take_ownership(s: String) -> usize {
    println!("I own this string now: \"{s}\"");
    s.len()
}

/// Borrows a `&String` — the caller retains ownership.
fn borrow_string(s: &String) -> usize {
    println!("I'm just borrowing: \"{s}\"");
    s.len()
}

/// Accepts `&str`, the idiomatic choice — works with both `&String` and
/// string literals, because `&String` auto-derefs to `&str`.
fn borrow_str(s: &str) -> usize {
    println!("Borrowed as &str: \"{s}\"");
    s.len()
}

fn main() {
    // ── Move semantics ──────────────────────────────────────────────
    let greeting = String::from("Hello, Rust!");
    let len = take_ownership(greeting);
    println!("Length was: {len}");

    // Uncommenting the next line would cause a compile error:
    //   "value used here after move"
    // println!("{greeting}");

    // ── Borrowing with &String ──────────────────────────────────────
    let name = String::from("Ferris");
    let len = borrow_string(&name);
    println!("\"{name}\" is still mine and has {len} chars");

    // ── Borrowing with &str (idiomatic) ─────────────────────────────
    let language = String::from("Rust");
    let len = borrow_str(&language); // &String coerces to &str
    println!("\"{language}\" is still mine and has {len} chars");

    let literal_len = borrow_str("literal"); // &str directly
    println!("Literal length: {literal_len}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_transfers_ownership_and_returns_correct_len() {
        let s = String::from("ownership");
        let len = take_ownership(s);
        assert_eq!(len, 9);
        // `s` is no longer accessible here — that's the whole point.
    }

    #[test]
    fn borrow_string_preserves_caller_access() {
        let s = String::from("borrow me");
        let len = borrow_string(&s);
        assert_eq!(len, 9);
        // The original `s` is still valid after borrowing.
        assert_eq!(s, "borrow me");
    }

    #[test]
    fn borrow_str_works_with_string_ref() {
        let s = String::from("Rust");
        let len = borrow_str(&s);
        assert_eq!(len, 4);
        assert_eq!(s, "Rust");
    }

    #[test]
    fn borrow_str_works_with_literal() {
        let len = borrow_str("hello");
        assert_eq!(len, 5);
    }

    #[test]
    fn borrow_str_with_empty_string() {
        let empty = String::new();
        let len = borrow_str(&empty);
        assert_eq!(len, 0);
        assert_eq!(empty, "");
    }
}
