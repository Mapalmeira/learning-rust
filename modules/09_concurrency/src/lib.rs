//! Module 9: threads, channels and shared state.
//!
//! Replace each `todo!()` with a working implementation.
//! Each exercise lives in its own file, `src/exNN_<name>.rs`, with its tests at the bottom.
//! The exercises after the module's own topic are review: they mix in ideas from earlier modules.
//! Run the tests of this module with `cargo test -p concurrency`.
//! Run a single exercise with a filter, for example `cargo test -p concurrency ex03`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

#[cfg(test)]
test_guard::cap_memory!();

mod ex01_parallel_sum;
mod ex02_count_with_mutex;
mod ex03_square_pipeline;
mod ex04_parallel_word_count;
mod ex05_squares_in_threads;
mod ex06_scoped_max;
mod ex07_collect_messages;
mod ex08_multi_producer;
mod ex09_parallel_parse;
mod ex10_shared_frequency;
mod ex11_run_jobs;
mod ex12_count_primes;

pub use ex01_parallel_sum::*;
pub use ex02_count_with_mutex::*;
pub use ex03_square_pipeline::*;
pub use ex04_parallel_word_count::*;
pub use ex05_squares_in_threads::*;
pub use ex06_scoped_max::*;
pub use ex07_collect_messages::*;
pub use ex08_multi_producer::*;
pub use ex09_parallel_parse::*;
pub use ex10_shared_frequency::*;
pub use ex11_run_jobs::*;
pub use ex12_count_primes::*;
