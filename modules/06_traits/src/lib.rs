//! Module 6: generics and traits.
//!
//! Replace each `todo!()` with a working implementation.
//! Each exercise lives in its own file, `src/exNN_<name>.rs`, with its tests at the bottom.
//! The exercises after the module's own topic are review: they mix in ideas from earlier modules.
//! Run the tests of this module with `cargo test -p traits`.
//! Run a single exercise with a filter, for example `cargo test -p traits ex03`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

#[cfg(test)]
test_guard::cap_memory!();

mod ex01_largest;
mod ex02_describe;
mod ex03_area;
mod ex04_vector2;
mod ex05_stack;
mod ex06_count_matching;
mod ex07_display_point;
mod ex08_fraction;
mod ex09_shape_trait;
mod ex10_pair;
mod ex11_countdown;
mod ex12_sum_all;
mod ex13_temperature_newtypes;
mod ex14_plugins;
mod ex15_frequencies;

pub use ex01_largest::*;
pub use ex02_describe::*;
pub use ex03_area::*;
pub use ex04_vector2::*;
pub use ex05_stack::*;
pub use ex06_count_matching::*;
pub use ex07_display_point::*;
pub use ex08_fraction::*;
pub use ex09_shape_trait::*;
pub use ex10_pair::*;
pub use ex11_countdown::*;
pub use ex12_sum_all::*;
pub use ex13_temperature_newtypes::*;
pub use ex14_plugins::*;
pub use ex15_frequencies::*;
