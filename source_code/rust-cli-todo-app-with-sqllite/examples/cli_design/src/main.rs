//! # Example 2 — CLI Design
//!
//! Demonstrates how to model a todo CLI with **clap**'s derive API:
//!
//!   • `Cli` — top-level parser (app name, version, global flags)
//!   • `Commands` — subcommand enum with Add / List / Complete / Delete
//!
//! Each variant carries only the arguments it needs, making the shape of
//! valid input self-documenting and compile-time checked.
//!
//! Run with:
//!   cargo run -p cli_design -- add "Buy milk"
//!   cargo run -p cli_design -- list
//!   cargo run -p cli_design -- complete 1
//!   cargo run -p cli_design -- delete 1

use clap::{Parser, Subcommand};

// ---------------------------------------------------------------------------
// Top-level CLI struct
// ---------------------------------------------------------------------------

/// A simple command-line todo manager backed by SQLite.
///
/// Clap reads the doc-comment above and uses it as the application description
/// shown in `--help` output.
#[derive(Debug, Parser)]
#[command(
    name    = "todo",
    version = "0.1.0",
    about   = "Manage your todos from the terminal"
)]
pub struct Cli {
    /// Which action to perform.
    #[command(subcommand)]
    pub command: Commands,
}

// ---------------------------------------------------------------------------
// Subcommand enum
// ---------------------------------------------------------------------------

/// Every variant corresponds to one sub-command the user can invoke.
#[derive(Debug, Subcommand, PartialEq)]
pub enum Commands {
    /// Add a new todo item.
    ///
    /// Example: todo add "Write unit tests"
    Add {
        /// The text content of the todo.
        title: String,
    },

    /// List all pending and completed todos.
    List,

    /// Mark a todo as completed.
    ///
    /// Example: todo complete 3
    Complete {
        /// The numeric ID of the todo to complete.
        id: i64,
    },

    /// Permanently remove a todo.
    ///
    /// Example: todo delete 3
    Delete {
        /// The numeric ID of the todo to delete.
        id: i64,
    },
}

// ---------------------------------------------------------------------------
// main — demonstrates live parsing from real argv
// ---------------------------------------------------------------------------

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add { title } => {
            println!("➕ Adding todo: \"{title}\"");
        }
        Commands::List => {
            println!("📋 Listing all todos…");
        }
        Commands::Complete { id } => {
            println!("✅ Marking todo #{id} as complete");
        }
        Commands::Delete { id } => {
            println!("🗑️  Deleting todo #{id}");
        }
    }
}

// ---------------------------------------------------------------------------
// Tests — parse hardcoded arg vectors and assert correct variant
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::{Cli, Commands};
    use clap::Parser;

    fn parse(args: &[&str]) -> Commands {
        // The first element is the binary name; clap skips it.
        Cli::parse_from(args).command
    }

    #[test]
    fn test_add_subcommand() {
        let cmd = parse(&["todo", "add", "Buy groceries"]);
        assert_eq!(
            cmd,
            Commands::Add {
                title: "Buy groceries".to_string()
            }
        );
    }

    #[test]
    fn test_list_subcommand() {
        let cmd = parse(&["todo", "list"]);
        assert_eq!(cmd, Commands::List);
    }

    #[test]
    fn test_complete_subcommand() {
        let cmd = parse(&["todo", "complete", "42"]);
        assert_eq!(cmd, Commands::Complete { id: 42 });
    }

    #[test]
    fn test_delete_subcommand() {
        let cmd = parse(&["todo", "delete", "7"]);
        assert_eq!(cmd, Commands::Delete { id: 7 });
    }

    /// Verify that the parser rejects an unknown subcommand.
    #[test]
    fn test_unknown_subcommand_fails() {
        let result = Cli::try_parse_from(["todo", "purge"]);
        assert!(result.is_err(), "Expected parse error for unknown subcommand");
    }

    /// Verify that `add` requires a title argument.
    #[test]
    fn test_add_missing_title_fails() {
        let result = Cli::try_parse_from(["todo", "add"]);
        assert!(result.is_err(), "Expected parse error when title is missing");
    }
}
