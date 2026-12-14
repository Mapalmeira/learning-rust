//! Module 4: error handling with `Result`, `?` and custom error types.
//!
//! Replace each `todo!()` with a working implementation.
//! Each exercise lives in its own file, `src/exNN_<name>.rs`, with its tests at the bottom.
//! The exercises after the module's own topic are review: they mix in ideas from earlier modules.
//! Run the tests of this module with `cargo test -p errors`.
//! Run a single exercise with a filter, for example `cargo test -p errors ex03`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

#[cfg(test)]
test_guard::cap_memory!();

mod ex01_parse_age;
mod ex02_age_error_display;
mod ex03_sum_numbers;
mod ex04_point_error_from;
mod ex05_parse_point;
mod ex06_parse_bool;
mod ex07_checked_divide;
mod ex08_parse_temperature;
mod ex09_average;
mod ex10_parse_hex_color;
mod ex11_account_errors;
mod ex12_parse_key_value;
mod ex13_parse_all;
mod ex14_get_at;
mod ex15_parse_time;

pub use ex01_parse_age::*;
pub use ex02_age_error_display::*;
pub use ex03_sum_numbers::*;
pub use ex04_point_error_from::*;
pub use ex05_parse_point::*;
pub use ex06_parse_bool::*;
pub use ex07_checked_divide::*;
pub use ex08_parse_temperature::*;
pub use ex09_average::*;
pub use ex10_parse_hex_color::*;
pub use ex11_account_errors::*;
pub use ex12_parse_key_value::*;
pub use ex13_parse_all::*;
pub use ex14_get_at::*;
pub use ex15_parse_time::*;
