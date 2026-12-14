//! Module 7: lifetimes.
//!
//! Replace each `todo!()` with a working implementation.
//! Each exercise lives in its own file, `src/exNN_<name>.rs`, with its tests at the bottom.
//! The exercises after the module's own topic are review: they mix in ideas from earlier modules.
//! Run the tests of this module with `cargo test -p lifetimes`.
//! Run a single exercise with a filter, for example `cargo test -p lifetimes ex03`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

#[cfg(test)]
test_guard::cap_memory!();

mod ex01_longest;
mod ex02_longest_line;
mod ex03_parser;
mod ex04_words_starting_with;
mod ex05_first_sentence;
mod ex06_longest_of;
mod ex07_parse_config;
mod ex08_split_pair;
mod ex09_fields;
mod ex10_common_prefix;
mod ex11_count_words;
mod ex12_max_by_score;

pub use ex01_longest::*;
pub use ex02_longest_line::*;
pub use ex03_parser::*;
pub use ex04_words_starting_with::*;
pub use ex05_first_sentence::*;
pub use ex06_longest_of::*;
pub use ex07_parse_config::*;
pub use ex08_split_pair::*;
pub use ex09_fields::*;
pub use ex10_common_prefix::*;
pub use ex11_count_words::*;
pub use ex12_max_by_score::*;
