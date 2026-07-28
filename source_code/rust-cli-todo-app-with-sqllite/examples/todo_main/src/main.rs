//! # Example 6 — Complete Main (todo_main)
//!
//! Wires together all previous examples into a working CLI todo app:
//!
//!   • Clap parses subcommands (Add / List / Complete / Delete)
//!   • `init_db` sets up the schema
//!   • A `match` dispatches each variant to the appropriate CRUD function
//!   • `TodoError` propagates all failures through `main` via `?`
//!
//! Run with:
//!   cargo run -p todo_main -- add "Write the article"
//!   cargo run -p todo_main -- list
//!   cargo run -p todo_main -- complete 1
//!   cargo run -p todo_main -- delete 1

use clap::{Parser, Subcommand};
use rusqlite::{Connection, params};
use thiserror::Error;

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

#[derive(Debug, Error)]
pub enum TodoError {
    #[error("Todo with id {0} was not found")]
    NotFound(i64),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

// ---------------------------------------------------------------------------
// CLI definition
// ---------------------------------------------------------------------------

/// A command-line todo manager backed by SQLite.
#[derive(Debug, Parser)]
#[command(name = "todo", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand, PartialEq)]
pub enum Commands {
    /// Add a new todo item.
    Add {
        /// Text content of the new todo.
        title: String,
    },
    /// List all todos.
    List,
    /// Mark a todo as completed.
    Complete {
        /// ID of the todo to complete.
        id: i64,
    },
    /// Delete a todo permanently.
    Delete {
        /// ID of the todo to delete.
        id: i64,
    },
}

// ---------------------------------------------------------------------------
// Domain model
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq)]
pub struct Todo {
    pub id:    i64,
    pub title: String,
    pub done:  bool,
}

// ---------------------------------------------------------------------------
// Database helpers
// ---------------------------------------------------------------------------

/// Create the todos table if it does not already exist.
pub fn init_db(conn: &Connection) -> Result<(), TodoError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS todos (
            id    INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT    NOT NULL,
            done  INTEGER NOT NULL DEFAULT 0
        );",
    )?;
    Ok(())
}

/// Insert a new todo and return its auto-assigned id.
pub fn add_todo(conn: &Connection, title: &str) -> Result<i64, TodoError> {
    conn.execute("INSERT INTO todos (title) VALUES (?1)", params![title])?;
    Ok(conn.last_insert_rowid())
}

/// Return all todos ordered by id.
pub fn list_todos(conn: &Connection) -> Result<Vec<Todo>, TodoError> {
    let mut stmt =
        conn.prepare("SELECT id, title, done FROM todos ORDER BY id ASC")?;
    let todos = stmt
        .query_map([], |row| {
            Ok(Todo {
                id:    row.get(0)?,
                title: row.get(1)?,
                done:  row.get::<_, i32>(2)? != 0,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(todos)
}

/// Mark a todo as completed; returns `TodoError::NotFound` if id is absent.
pub fn complete_todo(conn: &Connection, id: i64) -> Result<(), TodoError> {
    let rows = conn.execute(
        "UPDATE todos SET done = 1 WHERE id = ?1",
        params![id],
    )?;
    if rows == 0 {
        return Err(TodoError::NotFound(id));
    }
    Ok(())
}

/// Delete a todo; returns `TodoError::NotFound` if id is absent.
pub fn delete_todo(conn: &Connection, id: i64) -> Result<(), TodoError> {
    let rows =
        conn.execute("DELETE FROM todos WHERE id = ?1", params![id])?;
    if rows == 0 {
        return Err(TodoError::NotFound(id));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// main — parses real argv and dispatches to the correct CRUD function
// ---------------------------------------------------------------------------

fn main() -> Result<(), TodoError> {
    // 1. Parse command-line arguments with clap.
    let cli = Cli::parse();

    // 2. Open (or create) the database file in the current directory.
    let conn = Connection::open("todo.db")?;

    // 3. Ensure the schema exists (idempotent).
    init_db(&conn)?;

    // 4. Dispatch to the appropriate CRUD function.
    match cli.command {
        Commands::Add { title } => {
            let id = add_todo(&conn, &title)?;
            println!("✅ Added todo #{id}: \"{title}\"");
        }

        Commands::List => {
            let todos = list_todos(&conn)?;
            if todos.is_empty() {
                println!("No todos yet. Add one with: todo add \"…\"");
            } else {
                println!("{:<5} {:<8} {}", "ID", "STATUS", "TITLE");
                println!("{}", "-".repeat(40));
                for t in todos {
                    let status = if t.done { "✅ done" } else { "⬜ todo" };
                    println!("{:<5} {:<8} {}", t.id, status, t.title);
                }
            }
        }

        Commands::Complete { id } => {
            complete_todo(&conn, id)?;
            println!("✅ Marked todo #{id} as complete.");
        }

        Commands::Delete { id } => {
            delete_todo(&conn, id)?;
            println!("🗑️  Deleted todo #{id}.");
        }
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Tests — integration tests against in-memory SQLite
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn setup() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn
    }

    // --- add ----------------------------------------------------------------

    #[test]
    fn test_add_todo_returns_valid_id() {
        let conn = setup();
        let id = add_todo(&conn, "Hello, world!").unwrap();
        assert!(id > 0, "id should be positive");
    }

    // --- list ---------------------------------------------------------------

    #[test]
    fn test_list_todos_empty_initially() {
        let conn = setup();
        assert!(list_todos(&conn).unwrap().is_empty());
    }

    #[test]
    fn test_list_todos_returns_inserted_items() {
        let conn = setup();
        add_todo(&conn, "Alpha").unwrap();
        add_todo(&conn, "Beta").unwrap();
        let todos = list_todos(&conn).unwrap();
        assert_eq!(todos.len(), 2);
    }

    // --- complete -----------------------------------------------------------

    #[test]
    fn test_complete_marks_done() {
        let conn = setup();
        let id = add_todo(&conn, "Finish example").unwrap();
        complete_todo(&conn, id).unwrap();
        let todos = list_todos(&conn).unwrap();
        assert!(todos[0].done);
    }

    #[test]
    fn test_complete_nonexistent_returns_not_found() {
        let conn = setup();
        let err = complete_todo(&conn, 9999).unwrap_err();
        assert!(
            matches!(err, TodoError::NotFound(9999)),
            "Expected NotFound(9999), got {err:?}"
        );
    }

    // --- delete -------------------------------------------------------------

    #[test]
    fn test_delete_removes_item() {
        let conn = setup();
        let id = add_todo(&conn, "Remove me").unwrap();
        delete_todo(&conn, id).unwrap();
        assert!(list_todos(&conn).unwrap().is_empty());
    }

    #[test]
    fn test_delete_nonexistent_returns_not_found() {
        let conn = setup();
        let err = delete_todo(&conn, 9999).unwrap_err();
        assert!(matches!(err, TodoError::NotFound(9999)));
    }

    // --- full workflow -------------------------------------------------------

    #[test]
    fn test_full_workflow_add_list_complete_delete() {
        let conn = setup();

        // Add two items
        let id_a = add_todo(&conn, "Write article").unwrap();
        let id_b = add_todo(&conn, "Publish article").unwrap();

        // List: 2 items, both pending
        let todos = list_todos(&conn).unwrap();
        assert_eq!(todos.len(), 2);
        assert!(todos.iter().all(|t| !t.done));

        // Complete the first
        complete_todo(&conn, id_a).unwrap();
        let todos = list_todos(&conn).unwrap();
        let a = todos.iter().find(|t| t.id == id_a).unwrap();
        assert!(a.done, "id_a should be done");
        let b = todos.iter().find(|t| t.id == id_b).unwrap();
        assert!(!b.done, "id_b should still be pending");

        // Delete the second
        delete_todo(&conn, id_b).unwrap();
        let todos = list_todos(&conn).unwrap();
        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].id, id_a);
        assert!(todos[0].done);

        // Attempting to delete the already-deleted item returns NotFound
        let err = delete_todo(&conn, id_b).unwrap_err();
        assert!(matches!(err, TodoError::NotFound(_)));
    }
}
