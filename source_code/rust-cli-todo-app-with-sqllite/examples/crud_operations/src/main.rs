//! # Example 4 — CRUD Operations
//!
//! Demonstrates the four fundamental database operations for a todo app:
//!
//!   • `add_todo`     — INSERT with a parameterised query
//!   • `list_todos`   — SELECT all rows, mapped into `Todo` structs
//!   • `complete_todo`— UPDATE a single row by id
//!   • `delete_todo`  — DELETE a single row by id
//!
//! Important rusqlite patterns shown here:
//!   • `?` placeholders for safe parameterised queries (no SQL injection)
//!   • `query_map` to iterate lazily over result rows
//!   • `execute` for statements that return a row-count rather than rows
//!   • `last_insert_rowid` to retrieve the auto-assigned primary key
//!
//! Run with:  cargo run -p crud_operations

use rusqlite::{Connection, Result, params};

// ---------------------------------------------------------------------------
// Domain model
// ---------------------------------------------------------------------------

/// A single todo item as returned from the database.
#[derive(Debug, PartialEq)]
pub struct Todo {
    /// Auto-assigned primary key.
    pub id: i64,
    /// The text content of the task.
    pub title: String,
    /// `false` = pending, `true` = completed.
    pub done: bool,
}

// ---------------------------------------------------------------------------
// Schema helper (reused in tests)
// ---------------------------------------------------------------------------

/// Create the todos table in *conn* if it doesn't already exist.
pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS todos (
            id    INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT    NOT NULL,
            done  INTEGER NOT NULL DEFAULT 0
        );",
    )
}

// ---------------------------------------------------------------------------
// CRUD functions
// ---------------------------------------------------------------------------

/// Insert a new todo and return its auto-assigned id.
///
/// # Example
/// ```no_run
/// let id = add_todo(&conn, "Write tests")?;
/// println!("Created todo #{id}");
/// ```
pub fn add_todo(conn: &Connection, title: &str) -> Result<i64> {
    conn.execute("INSERT INTO todos (title) VALUES (?1)", params![title])?;
    Ok(conn.last_insert_rowid())
}

/// Return all todos ordered by id ascending.
pub fn list_todos(conn: &Connection) -> Result<Vec<Todo>> {
    let mut stmt =
        conn.prepare("SELECT id, title, done FROM todos ORDER BY id ASC")?;

    let todos = stmt
        .query_map([], |row| {
            Ok(Todo {
                id:    row.get(0)?,
                title: row.get(1)?,
                // SQLite stores booleans as INTEGER 0/1
                done:  row.get::<_, i32>(2)? != 0,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    Ok(todos)
}

/// Mark the todo with the given *id* as completed.
///
/// Returns the number of rows affected (0 if the id does not exist).
pub fn complete_todo(conn: &Connection, id: i64) -> Result<usize> {
    conn.execute(
        "UPDATE todos SET done = 1 WHERE id = ?1",
        params![id],
    )
}

/// Permanently delete the todo with the given *id*.
///
/// Returns the number of rows affected (0 if the id does not exist).
pub fn delete_todo(conn: &Connection, id: i64) -> Result<usize> {
    conn.execute("DELETE FROM todos WHERE id = ?1", params![id])
}

// ---------------------------------------------------------------------------
// main — quick demo
// ---------------------------------------------------------------------------

fn main() {
    let conn = Connection::open_in_memory().expect("open db");
    init_db(&conn).expect("init schema");

    let id1 = add_todo(&conn, "Buy milk").unwrap();
    let id2 = add_todo(&conn, "Write Rust article").unwrap();

    println!("Added two todos (ids {id1} and {id2}).");

    for todo in list_todos(&conn).unwrap() {
        let status = if todo.done { "✅" } else { "⬜" };
        println!("  {status} [{}] {}", todo.id, todo.title);
    }

    complete_todo(&conn, id1).unwrap();
    println!("\nCompleted todo #{id1}.");

    delete_todo(&conn, id2).unwrap();
    println!("Deleted todo #{id2}.\n");

    println!("Final list:");
    for todo in list_todos(&conn).unwrap() {
        let status = if todo.done { "✅" } else { "⬜" };
        println!("  {status} [{}] {}", todo.id, todo.title);
    }
}

// ---------------------------------------------------------------------------
// Tests — integration-style, all against an in-memory SQLite database
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    /// Helper: create a fresh in-memory database with the schema applied.
    fn setup() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn
    }

    // --- add_todo -----------------------------------------------------------

    #[test]
    fn test_add_returns_incrementing_ids() {
        let conn = setup();
        let id1 = add_todo(&conn, "Task A").unwrap();
        let id2 = add_todo(&conn, "Task B").unwrap();
        assert!(id1 < id2, "Second insert should have a higher id");
    }

    // --- list_todos ---------------------------------------------------------

    #[test]
    fn test_list_returns_all_todos() {
        let conn = setup();
        add_todo(&conn, "First").unwrap();
        add_todo(&conn, "Second").unwrap();

        let todos = list_todos(&conn).unwrap();
        assert_eq!(todos.len(), 2, "Expected 2 todos, got {}", todos.len());
    }

    #[test]
    fn test_list_empty_database() {
        let conn = setup();
        let todos = list_todos(&conn).unwrap();
        assert!(todos.is_empty(), "Fresh database should have no todos");
    }

    #[test]
    fn test_new_todo_is_not_done() {
        let conn = setup();
        add_todo(&conn, "Check me").unwrap();
        let todos = list_todos(&conn).unwrap();
        assert!(!todos[0].done, "Newly added todo should have done=false");
    }

    // --- complete_todo ------------------------------------------------------

    #[test]
    fn test_complete_sets_done_flag() {
        let conn = setup();
        let id = add_todo(&conn, "Finish article").unwrap();

        let rows_affected = complete_todo(&conn, id).unwrap();
        assert_eq!(rows_affected, 1);

        let todos = list_todos(&conn).unwrap();
        assert!(todos[0].done, "Todo should be marked done after complete_todo");
    }

    #[test]
    fn test_complete_nonexistent_id_affects_zero_rows() {
        let conn = setup();
        let rows = complete_todo(&conn, 9999).unwrap();
        assert_eq!(rows, 0);
    }

    // --- delete_todo --------------------------------------------------------

    #[test]
    fn test_delete_removes_the_todo() {
        let conn = setup();
        let id1 = add_todo(&conn, "Keep this").unwrap();
        let id2 = add_todo(&conn, "Delete this").unwrap();

        delete_todo(&conn, id2).unwrap();

        let todos = list_todos(&conn).unwrap();
        assert_eq!(todos.len(), 1, "Expected 1 todo after deletion");
        assert_eq!(todos[0].id, id1);
    }

    #[test]
    fn test_delete_nonexistent_id_affects_zero_rows() {
        let conn = setup();
        let rows = delete_todo(&conn, 9999).unwrap();
        assert_eq!(rows, 0);
    }

    // --- combined workflow --------------------------------------------------

    #[test]
    fn test_full_add_list_complete_delete_workflow() {
        let conn = setup();

        // Add
        let id_a = add_todo(&conn, "Alpha").unwrap();
        let id_b = add_todo(&conn, "Beta").unwrap();

        // List: 2 items, both pending
        let todos = list_todos(&conn).unwrap();
        assert_eq!(todos.len(), 2);
        assert!(todos.iter().all(|t| !t.done));

        // Complete one
        complete_todo(&conn, id_a).unwrap();
        let todos = list_todos(&conn).unwrap();
        let alpha = todos.iter().find(|t| t.id == id_a).unwrap();
        assert!(alpha.done, "Alpha should be completed");

        // Delete the other
        delete_todo(&conn, id_b).unwrap();
        let todos = list_todos(&conn).unwrap();
        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].id, id_a);
        assert!(todos[0].done);
    }
}
