# Rust CLI Todo App with SQLite — Implementation Plan

## Overview

Six crate examples, each demonstrating a specific aspect of building a Rust CLI todo app.
All crates live under `examples/` and are members of the Cargo workspace.

---

## Examples

### Example 1: `project_setup`
**Goal:** Show Cargo.toml dependency declaration and a minimal main that opens SQLite.

Steps:
- [x] Create `examples/project_setup/Cargo.toml` with `rusqlite` and `clap` deps
- [x] Create `examples/project_setup/src/main.rs` with a 10-line main
- [x] Add unit test: open in-memory SQLite, assert success
- [x] `cargo check -p project_setup` passes
- [x] `cargo test -p project_setup` passes

---

### Example 2: `cli_design`
**Goal:** Demonstrate clap derive-based Parser + Subcommand enum with Add/List/Complete/Delete.

Steps:
- [x] Create `examples/cli_design/Cargo.toml`
- [x] Create `examples/cli_design/src/main.rs` with Parser struct and Subcommand enum
- [x] Add unit tests parsing hardcoded arg vectors for each subcommand variant
- [x] `cargo check -p cli_design` passes
- [x] `cargo test -p cli_design` passes

---

### Example 3: `db_schema`
**Goal:** Show `init_db` function with `CREATE TABLE IF NOT EXISTS`.

Steps:
- [x] Create `examples/db_schema/Cargo.toml`
- [x] Create `examples/db_schema/src/main.rs` with `init_db` accepting a `Connection`
- [x] Add unit test: in-memory DB → call `init_db` → verify table via `pragma_table_info`
- [x] `cargo check -p db_schema` passes
- [x] `cargo test -p db_schema` passes

---

### Example 4: `crud_operations`
**Goal:** Demonstrate add/list/complete/delete functions with parameterized rusqlite queries.

Steps:
- [x] Create `examples/crud_operations/Cargo.toml`
- [x] Create `examples/crud_operations/src/main.rs` with `Todo` struct + CRUD fns
- [x] Add integration tests: add two todos → list (assert count 2) → complete one → delete one → verify
- [x] `cargo check -p crud_operations` passes
- [x] `cargo test -p crud_operations` passes

---

### Example 5: `error_handling`
**Goal:** Custom `TodoError` enum with `thiserror`, `From` impls for rusqlite & io errors.

Steps:
- [x] Create `examples/error_handling/Cargo.toml` with `thiserror` dep
- [x] Create `examples/error_handling/src/main.rs` with `TodoError` enum
- [x] Add unit test: trigger `NotFound` variant, assert `Display` output
- [x] `cargo check -p error_handling` passes
- [x] `cargo test -p error_handling` passes

---

### Example 6: `todo_main`
**Goal:** Complete main wiring clap parsing → CRUD operations via match.

Steps:
- [x] Create `examples/todo_main/Cargo.toml`
- [x] Create `examples/todo_main/src/main.rs` with full main (parse → init_db → dispatch)
- [x] Add integration test: add → list → complete → delete against in-memory DB
- [x] `cargo check -p todo_main` passes
- [x] `cargo test -p todo_main` passes

---

## Completion Gate

- [x] All 6 crates pass `cargo check`
- [x] All 6 crates pass `cargo test`
- [x] `cargo test --workspace` passes from root (34 tests total, 0 failures)
- [x] `.done` file created

---

## Learnings

- **rusqlite `bundled` feature**: Using `features = ["bundled"]` compiles SQLite from source, eliminating any system-library dependency. This is the simplest approach for examples and CI.
- **rusqlite 0.31 vs latest**: The workspace resolves to `rusqlite 0.31.0` (latest compatible with the semver `"0.31"` pin). The `params![]` macro and `query_map` API are unchanged between 0.28 and 0.31.
- **Boolean storage**: SQLite has no native BOOLEAN type; we store `done` as `INTEGER DEFAULT 0` and convert with `row.get::<_, i32>(2)? != 0` on read.
- **`pragma_table_info`**: Used as `SELECT … FROM pragma_table_info('tablename')` (table-valued function syntax) which works reliably across SQLite 3.x versions for checking column existence.
- **`execute_batch` vs `execute`**: `execute_batch` is the right choice for DDL statements since it accepts a semicolon-separated string and returns `()` rather than a row count.
- **Clap `try_parse_from`**: Use `Cli::try_parse_from(args)` in tests to capture parse errors as `Result` without panicking or printing to stderr.
- **thiserror `#[from]` attribute**: Placing `#[from]` on an enum variant's single tuple field auto-generates `impl From<SourceError> for TodoError` — the variant must wrap the source type directly.
- **`last_insert_rowid`**: Must be called on the same `Connection` immediately after `execute`; it returns the rowid of the most recent INSERT on that connection.
- **Test isolation with in-memory DB**: Each test gets its own `Connection::open_in_memory()`, so tests are fully isolated with no shared state or file cleanup needed.

