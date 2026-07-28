//! # Borrowing and References: Using Without Taking
//!
//! This crate demonstrates Rust's borrowing rules:
//!
//! * **Immutable references (`&T`)** — you can have *many* readers at once.
//! * **Mutable references (`&mut T`)** — you can have *exactly one* writer,
//!   and no readers at the same time.
//!
//! These rules are enforced at compile time, preventing data races and
//! aliased mutation without any runtime cost.

pub mod borrowing_refs;
