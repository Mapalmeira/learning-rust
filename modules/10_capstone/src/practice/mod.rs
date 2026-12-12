//! Review exercises for the whole course, one per file, numbered after the six exercises of the project.
//!
//! Each one combines ideas from several modules around the theme of the capstone: stores, parsers and reports.
//! They do not depend on `command` or `store`, so you can do them in any order, before or after the project.
//! Run them with `cargo test -p capstone practice`, or one at a time with a filter such as `ex11`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

mod ex07_parse_duration;
mod ex08_inventory;
mod ex09_recent_list;
mod ex10_tokenize;
mod ex11_eval_rpn;
mod ex12_storage_trait;
mod ex13_keys_with_prefix;
mod ex14_undo_store;
mod ex15_shared_store;
mod ex16_thread_safe_store;
mod ex17_parse_table;
mod ex18_histogram;

pub use ex07_parse_duration::*;
pub use ex08_inventory::*;
pub use ex09_recent_list::*;
pub use ex10_tokenize::*;
pub use ex11_eval_rpn::*;
pub use ex12_storage_trait::*;
pub use ex13_keys_with_prefix::*;
pub use ex14_undo_store::*;
pub use ex15_shared_store::*;
pub use ex16_thread_safe_store::*;
pub use ex17_parse_table::*;
pub use ex18_histogram::*;
