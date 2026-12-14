//! Module 8: `Box`, `Rc`, `RefCell` and `Drop`.
//!
//! Replace each `todo!()` with a working implementation.
//! Each exercise lives in its own file, `src/exNN_<name>.rs`, with its tests at the bottom.
//! The exercises after the module's own topic are review: they mix in ideas from earlier modules.
//! Run the tests of this module with `cargo test -p smart_pointers`.
//! Run a single exercise with a filter, for example `cargo test -p smart_pointers ex03`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

#[cfg(test)]
test_guard::cap_memory!();

mod ex01_bst;
mod ex02_shared_log;
mod ex03_guard;
mod ex04_cons_list;
mod ex05_expression;
mod ex06_shared_counter;
mod ex07_pipeline;
mod ex08_family_tree;
mod ex09_registry;

pub use ex01_bst::*;
pub use ex02_shared_log::*;
pub use ex03_guard::*;
pub use ex04_cons_list::*;
pub use ex05_expression::*;
pub use ex06_shared_counter::*;
pub use ex07_pipeline::*;
pub use ex08_family_tree::*;
pub use ex09_registry::*;
