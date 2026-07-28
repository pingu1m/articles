//! # Example 5 — Error Handling
//!
//! Demonstrates idiomatic Rust error handling for a todo app using the
//! **thiserror** crate:
//!
//!   • A custom `TodoError` enum with `#[derive(thiserror::Error)]`
//!   • Human-readable `#[error("…")]` format strings
//!   • Automatic `From` impls so `?` works with `rusqlite::Error` and
//!     `std::io::Error` without any boilerplate
//!
//! Why a custom error type?
//!   Using `Box<dyn Error>` works for quick scripts, but a typed enum lets
//!   callers *match* on specific failures — e.g. treat "not found" differently
//!   from a database I/O error — without downcasting.
//!
//! Run with:  cargo run -p error_handling

use thiserror::Error;

// ---------------------------------------------------------------------------
// Custom error type
// ---------------------------------------------------------------------------

/// All errors that can occur in the todo application.
#[derive(Debug, Error)]
pub enum TodoError {
    /// A todo with the requested id does not exist in the database.
    ///
    /// The `{0}` placeholder is filled by the id at the call site.
    #[error("Todo with id {0} was not found")]
    NotFound(i64),

    /// A SQLite operation failed.
    ///
    /// `#[from]` generates `impl From<rusqlite::Error> for TodoError`
    /// automatically, so `?` on any `rusqlite::Result` just works.
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    /// A filesystem or I/O operation failed (e.g. opening a db file).
    ///
    /// `#[from]` generates `impl From<std::io::Error> for TodoError`.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

// ---------------------------------------------------------------------------
// Example function that returns our custom error
// ---------------------------------------------------------------------------

/// Retrieve a todo by id, returning `TodoError::NotFound` when it is absent.
///
/// In a real app `conn` would be used to run a SELECT; here we simulate it
/// with a simple None check to keep the example focused on error handling.
pub fn get_todo(id: i64) -> Result<String, TodoError> {
    // Simulate "no row found" for ids > 100
    if id > 100 {
        return Err(TodoError::NotFound(id));
    }
    Ok(format!("Todo #{id}: example task"))
}

// ---------------------------------------------------------------------------
// main
// ---------------------------------------------------------------------------

fn main() {
    match get_todo(1) {
        Ok(todo) => println!("✅ Found: {todo}"),
        Err(e)   => println!("❌ Error: {e}"),
    }

    match get_todo(999) {
        Ok(todo) => println!("✅ Found: {todo}"),
        Err(e)   => println!("❌ Error: {e}"),
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::{TodoError, get_todo};

    // --- NotFound variant ---------------------------------------------------

    #[test]
    fn test_not_found_display_message() {
        let err = TodoError::NotFound(42);
        assert_eq!(err.to_string(), "Todo with id 42 was not found");
    }

    #[test]
    fn test_get_todo_returns_not_found_for_large_id() {
        let result = get_todo(999);
        assert!(result.is_err());

        match result.unwrap_err() {
            TodoError::NotFound(id) => assert_eq!(id, 999),
            other => panic!("Expected NotFound, got {other:?}"),
        }
    }

    #[test]
    fn test_get_todo_returns_ok_for_valid_id() {
        let result = get_todo(1);
        assert!(result.is_ok());
    }

    // --- From<rusqlite::Error> conversion -----------------------------------

    #[test]
    fn test_database_error_display_contains_source() {
        // Trigger a real rusqlite error: query on a non-existent table.
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        let rusqlite_err: rusqlite::Error = conn
            .execute("SELECT * FROM nonexistent", [])
            .unwrap_err();

        // Use `From` to convert into TodoError
        let todo_err: TodoError = rusqlite_err.into();
        let msg = todo_err.to_string();
        assert!(
            msg.starts_with("Database error:"),
            "Expected message to start with 'Database error:', got: {msg}"
        );
    }

    // --- From<io::Error> conversion -----------------------------------------

    #[test]
    fn test_io_error_conversion() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file missing");
        let todo_err: TodoError = io_err.into();
        let msg = todo_err.to_string();
        assert!(
            msg.starts_with("I/O error:"),
            "Expected 'I/O error:' prefix, got: {msg}"
        );
    }

    // --- Error trait --------------------------------------------------------

    /// `TodoError` must implement `std::error::Error` (required by `thiserror`).
    #[test]
    fn test_implements_std_error() {
        let err: &dyn std::error::Error = &TodoError::NotFound(1);
        // If this compiles and runs, the trait is implemented.
        let _ = err.to_string();
    }
}
