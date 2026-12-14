//! Module 2: ownership, borrowing and slices.
//!
//! Replace each `todo!()` with a working implementation.
//! Each exercise lives in its own file, `src/exNN_<name>.rs`, with its tests at the bottom.
//! The exercises after the module's own topic are review: they mix in ideas from earlier modules.
//! Run the tests of this module with `cargo test -p ownership`.
//! Run a single exercise with a filter, for example `cargo test -p ownership ex03`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

#[cfg(test)]
test_guard::cap_memory!();

mod ex01_count_vowels;
mod ex02_first_word;
mod ex03_append_exclamation;
mod ex04_shout;
mod ex05_double_in_place;
mod ex06_swap_ends;
mod ex07_count_char;
mod ex08_last_word;
mod ex09_remove_spaces;
mod ex10_capitalize;
mod ex11_sum_slice;
mod ex12_reverse_in_place;
mod ex13_longest_word;
mod ex14_fizzbuzz_line;
mod ex15_clamp_all;
mod ex16_join_words;
mod ex17_zero_non_primes;
mod ex18_inner;

pub use ex01_count_vowels::*;
pub use ex02_first_word::*;
pub use ex03_append_exclamation::*;
pub use ex04_shout::*;
pub use ex05_double_in_place::*;
pub use ex06_swap_ends::*;
pub use ex07_count_char::*;
pub use ex08_last_word::*;
pub use ex09_remove_spaces::*;
pub use ex10_capitalize::*;
pub use ex11_sum_slice::*;
pub use ex12_reverse_in_place::*;
pub use ex13_longest_word::*;
pub use ex14_fizzbuzz_line::*;
pub use ex15_clamp_all::*;
pub use ex16_join_words::*;
pub use ex17_zero_non_primes::*;
pub use ex18_inner::*;
