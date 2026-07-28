//! # Example 1 — Project Setup
//!
//! This crate shows the minimal skeleton of a Rust CLI todo app:
//!   • Cargo.toml already declares `clap` and `rusqlite` (see the manifest).
//!   • `main` opens an in-memory SQLite connection and confirms it works.
//!
//! Run with:  cargo run -p project_setup

use rusqlite::Connection;

fn main() {
    // Open an in-memory SQLite database.
    // For a real app you would pass a file path, e.g. Connection::open("todo.db").
    let conn = Connection::open_in_memory()
        .expect("Failed to open in-memory SQLite database");

    // A quick sanity-check query: ask SQLite for its version string.
    let version: String = conn
        .query_row("SELECT sqlite_version()", [], |row| row.get(0))
        .expect("Failed to query SQLite version");

    println!("✅ SQLite connection established. Version: {version}");
    println!("👋 Welcome to the Rust CLI Todo App!");
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    /// Opening an in-memory connection must succeed without panicking.
    #[test]
    fn test_open_in_memory_connection_succeeds() {
        let conn = Connection::open_in_memory();
        assert!(
            conn.is_ok(),
            "Expected in-memory connection to succeed, got: {:?}",
            conn.err()
        );
    }

    /// Confirm we can run a trivial query on the fresh connection.
    #[test]
    fn test_sqlite_version_query() {
        let conn = Connection::open_in_memory().unwrap();
        let version: String = conn
            .query_row("SELECT sqlite_version()", [], |row| row.get(0))
            .unwrap();
        // Version string should look like "3.x.y"
        assert!(
            version.starts_with('3'),
            "Expected SQLite 3.x, got: {version}"
        );
    }
}
