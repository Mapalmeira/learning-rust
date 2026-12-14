//! Module 3: structs, enums, pattern matching and `Option`.
//!
//! Replace each `todo!()` with a working implementation.
//! Each exercise lives in its own file, `src/exNN_<name>.rs`, with its tests at the bottom.
//! The exercises after the module's own topic are review: they mix in ideas from earlier modules.
//! Run the tests of this module with `cargo test -p structs_enums`.
//! Run a single exercise with a filter, for example `cargo test -p structs_enums ex03`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

#[cfg(test)]
test_guard::cap_memory!();

mod ex01_rectangle;
mod ex02_shape_area;
mod ex03_safe_divide;
mod ex04_first_even;
mod ex05_stack_machine;
mod ex06_point;
mod ex07_traffic_light;
mod ex08_coins;
mod ex09_find_index;
mod ex10_max_of;
mod ex11_walk;
mod ex12_counter;
mod ex13_temperature;
mod ex14_option_combinators;
mod ex15_bank_account;

pub use ex01_rectangle::*;
pub use ex02_shape_area::*;
pub use ex03_safe_divide::*;
pub use ex04_first_even::*;
pub use ex05_stack_machine::*;
pub use ex06_point::*;
pub use ex07_traffic_light::*;
pub use ex08_coins::*;
pub use ex09_find_index::*;
pub use ex10_max_of::*;
pub use ex11_walk::*;
pub use ex12_counter::*;
pub use ex13_temperature::*;
pub use ex14_option_combinators::*;
pub use ex15_bank_account::*;
