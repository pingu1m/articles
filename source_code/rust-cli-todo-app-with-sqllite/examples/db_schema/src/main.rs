//! # Example 3 — Database Schema
//!
//! Demonstrates how to initialise the SQLite schema for the todo app.
//!
//! Key points:
//!   • `init_db` accepts a shared reference to a `Connection` so the caller
//!     keeps ownership — no need to pass it back.
//!   • `CREATE TABLE IF NOT EXISTS` makes the function idempotent: calling it
//!     twice on the same database is safe and does nothing on the second call.
//!   • The `done` column uses INTEGER (0/1) to store a boolean; SQLite has no
//!     native BOOLEAN type.
//!
//! Run with:  cargo run -p db_schema

use rusqlite::{Connection, Result};

// ---------------------------------------------------------------------------
// Schema migration
// ---------------------------------------------------------------------------

/// Initialise the todos table if it does not already exist.
///
/// # Arguments
/// * `conn` — an open rusqlite connection (in-memory or file-backed).
///
/// # Errors
/// Returns a `rusqlite::Error` if the DDL statement fails.
pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS todos (
            id    INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT    NOT NULL,
            done  INTEGER NOT NULL DEFAULT 0   -- 0 = pending, 1 = completed
        );",
    )
}

// ---------------------------------------------------------------------------
// main
// ---------------------------------------------------------------------------

fn main() {
    let conn = Connection::open_in_memory()
        .expect("Failed to open in-memory database");

    init_db(&conn).expect("Failed to initialise schema");

    println!("✅ Database schema initialised successfully.");
    println!("   Table `todos` is ready (id, title, done).");
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::init_db;
    use rusqlite::Connection;

    /// After calling `init_db`, the `todos` table must exist.
    #[test]
    fn test_todos_table_exists_after_init() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).expect("init_db should not fail on a fresh connection");

        // `pragma_table_info` returns one row per column; if the table does
        // not exist it returns zero rows.
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('todos')",
                [],
                |row| row.get(0),
            )
            .unwrap();

        assert!(
            count > 0,
            "Expected pragma_table_info to return columns for 'todos', got 0"
        );
    }

    /// The schema must contain exactly the three expected columns.
    #[test]
    fn test_column_names() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let mut stmt = conn
            .prepare("SELECT name FROM pragma_table_info('todos') ORDER BY cid")
            .unwrap();

        let names: Vec<String> = stmt
            .query_map([], |row| row.get(0))
            .unwrap()
            .map(|r| r.unwrap())
            .collect();

        assert_eq!(names, vec!["id", "title", "done"]);
    }

    /// Calling `init_db` twice must be idempotent (no error, table still exists).
    #[test]
    fn test_init_db_is_idempotent() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).expect("first call should succeed");
        init_db(&conn).expect("second call should also succeed (IF NOT EXISTS)");
    }
}
