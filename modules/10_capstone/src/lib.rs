//! Module 10 (capstone): an in-memory key-value store with a text command language.
//!
//! The crate is split in two modules, each in its own file:
//! `command` turns a line of text into a `Command`, and `store` executes commands.
//! The `practice` module holds review exercises for the whole course, one per file in `src/practice/`.
//! Run the tests with `cargo test -p capstone`, then try the shell with `cargo run -p capstone`.

#[cfg(test)]
test_guard::cap_memory!();

mod command;
pub mod practice;
mod store;

pub use command::{Command, ParseError};
pub use store::{Response, Store};
