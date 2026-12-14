//! Module 1: variables, types, functions and control flow.
//!
//! Replace each `todo!()` with a working implementation.
//! Each exercise lives in its own file, `src/exNN_<name>.rs`, with its tests at the bottom.
//! The exercises after the module's own topic are review: they mix in ideas from earlier modules.
//! Run the tests of this module with `cargo test -p basics`.
//! Run a single exercise with a filter, for example `cargo test -p basics ex03`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

#[cfg(test)]
test_guard::cap_memory!();

mod ex01_celsius_to_fahrenheit;
mod ex02_fizzbuzz;
mod ex03_fibonacci;
mod ex04_is_prime;
mod ex05_collatz_steps;
mod ex06_sum_of_digits;
mod ex07_factorial;
mod ex08_gcd;
mod ex09_is_leap_year;
mod ex10_letter_grade;
mod ex11_power;
mod ex12_min_max;
mod ex13_is_palindrome_number;
mod ex14_triangle_kind;
mod ex15_sum_of_multiples;

pub use ex01_celsius_to_fahrenheit::*;
pub use ex02_fizzbuzz::*;
pub use ex03_fibonacci::*;
pub use ex04_is_prime::*;
pub use ex05_collatz_steps::*;
pub use ex06_sum_of_digits::*;
pub use ex07_factorial::*;
pub use ex08_gcd::*;
pub use ex09_is_leap_year::*;
pub use ex10_letter_grade::*;
pub use ex11_power::*;
pub use ex12_min_max::*;
pub use ex13_is_palindrome_number::*;
pub use ex14_triangle_kind::*;
pub use ex15_sum_of_multiples::*;
