//! Module 10 (capstone): an in-memory key-value store with a text command language.
//!
//! The crate is split in two modules, each in its own file:
//! `command` turns a line of text into a `Command`, and `store` executes commands.
//! Run the tests with `cargo test -p capstone`, then try the shell with `cargo run -p capstone`.

mod command;
mod store;

pub use command::{Command, ParseError};
pub use store::{Response, Store};
