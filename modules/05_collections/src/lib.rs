//! Module 5: collections, iterators and closures.
//!
//! Replace each `todo!()` with a working implementation.
//! Each exercise lives in its own file, `src/exNN_<name>.rs`, with its tests at the bottom.
//! The exercises after the module's own topic are review: they mix in ideas from earlier modules.
//! Run the tests of this module with `cargo test -p collections`.
//! Run a single exercise with a filter, for example `cargo test -p collections ex03`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

#[cfg(test)]
test_guard::cap_memory!();

mod ex01_word_count;
mod ex02_squares_of_evens;
mod ex03_group_by_length;
mod ex04_top_n;
mod ex05_is_anagram;
mod ex06_closures;
mod ex07_char_frequency;
mod ex08_unique_sorted;
mod ex09_sum_of_odd_squares;
mod ex10_running_total;
mod ex11_count_where;
mod ex12_invert;
mod ex13_valid_ages;
mod ex14_dot_product;
mod ex15_chunk_sums;
mod ex16_make_counter;
mod ex17_compose;
mod ex18_parse_scores;

pub use ex01_word_count::*;
pub use ex02_squares_of_evens::*;
pub use ex03_group_by_length::*;
pub use ex04_top_n::*;
pub use ex05_is_anagram::*;
pub use ex06_closures::*;
pub use ex07_char_frequency::*;
pub use ex08_unique_sorted::*;
pub use ex09_sum_of_odd_squares::*;
pub use ex10_running_total::*;
pub use ex11_count_where::*;
pub use ex12_invert::*;
pub use ex13_valid_ages::*;
pub use ex14_dot_product::*;
pub use ex15_chunk_sums::*;
pub use ex16_make_counter::*;
pub use ex17_compose::*;
pub use ex18_parse_scores::*;
