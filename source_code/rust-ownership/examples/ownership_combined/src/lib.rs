//! # Putting It All Together: A Mini Project
//!
//! This crate demonstrates how **ownership**, **borrowing**, and **clone**
//! work together in a realistic mini-program.
//!
//! Three functions collaborate:
//!
//! | Function            | Ownership semantics                       |
//! |---------------------|-------------------------------------------|
//! | `build_greeting`    | Creates and **returns** an owned `String`. |
//! | `format_greeting`   | **Borrows** a `&str` — read-only access.   |
//! | `archive`           | **Clones** the greeting for safe storage.  |

/// Build an owned greeting `String` from a user's name.
///
/// The caller receives full ownership of the returned `String`,
/// meaning they are responsible for deciding when it is dropped.
pub fn build_greeting(name: &str) -> String {
    // `format!` allocates a new String on the heap.
    format!("Hello, {}! Welcome aboard.", name)
}

/// Format (decorate) a greeting for display.
///
/// Takes an **immutable borrow** (`&str`) so the caller retains
/// ownership of the original data.  We only need to *read* the
/// greeting — no reason to take ownership.
pub fn format_greeting(greeting: &str) -> String {
    // Build a decorated version without consuming the source.
    format!("*** {} ***", greeting)
}

/// Archive a greeting by **cloning** it into a `Vec`-based archive.
///
/// Cloning creates an independent copy.  Mutations to the archive
/// (or to the original) will not affect the other — this is exactly
/// the guarantee we want for an append-only log.
pub fn archive(greeting: &str, archive: &mut Vec<String>) {
    // `to_owned()` / `.clone()` on a `&str` produces a new `String`.
    archive.push(greeting.to_owned());
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    /// Smoke-test: `build_greeting` returns the expected content.
    #[test]
    fn test_build_greeting() {
        let greeting = build_greeting("Alice");
        assert!(greeting.contains("Alice"));
        assert!(greeting.contains("Welcome"));
    }

    /// `format_greeting` wraps the text without consuming the original.
    #[test]
    fn test_format_greeting_borrows() {
        let greeting = build_greeting("Bob");

        // Pass a borrow — `greeting` is still usable afterwards.
        let decorated = format_greeting(&greeting);

        assert!(decorated.starts_with("***"));
        assert!(decorated.ends_with("***"));
        assert!(decorated.contains("Bob"));

        // Prove the original is still alive and unmodified.
        assert!(greeting.contains("Bob"));
    }

    /// `archive` clones the greeting; the copy is independent.
    #[test]
    fn test_archive_creates_independent_copy() {
        let greeting = build_greeting("Carol");
        let mut log: Vec<String> = Vec::new();

        archive(&greeting, &mut log);

        // The archive now contains one entry …
        assert_eq!(log.len(), 1);
        assert!(log[0].contains("Carol"));

        // … and it is a *separate* allocation.
        // Mutating the archive entry must NOT affect the original.
        log[0].push_str(" (archived)");
        assert!(!greeting.contains("(archived)"),
            "Original greeting must be independent of the archived copy");
    }

    /// Integration-style test: orchestrate all three functions in sequence,
    /// just as a `main` function would.
    #[test]
    fn test_full_workflow() {
        // 1. Build an owned greeting (ownership created).
        let greeting = build_greeting("Dave");
        assert!(greeting.contains("Dave"));

        // 2. Borrow it for formatting (no ownership transfer).
        let fancy = format_greeting(&greeting);
        assert!(fancy.contains("Dave"));
        // Original is still perfectly usable.
        assert_eq!(greeting, "Hello, Dave! Welcome aboard.");

        // 3. Archive both the plain and fancy versions (cloning).
        let mut log: Vec<String> = Vec::new();
        archive(&greeting, &mut log);
        archive(&fancy, &mut log);
        assert_eq!(log.len(), 2);

        // 4. Drop the originals — the archive survives independently.
        drop(greeting);
        drop(fancy);

        assert!(log[0].contains("Dave"));
        assert!(log[1].starts_with("***"));
    }
}
