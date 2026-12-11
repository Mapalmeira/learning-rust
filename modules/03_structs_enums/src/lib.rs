//! Module 3: structs, enums, pattern matching and `Option`.
//!
//! Replace each `todo!()` with a working implementation.
//! Run the tests of this module with `cargo test -p structs_enums`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

use std::f64::consts::PI;

/// A rectangle described by its width and height.
#[derive(Debug, Clone, PartialEq)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    /// Exercise 1a. Creates a rectangle. This is an associated function: it has no `self`.
    pub fn new(width: f64, height: f64) -> Self {
        todo!()
    }

    /// Exercise 1b. Returns the area. `&self` borrows the rectangle read-only.
    pub fn area(&self) -> f64 {
        todo!()
    }

    /// Exercise 1c. Returns `true` when width and height are equal.
    pub fn is_square(&self) -> bool {
        todo!()
    }

    /// Exercise 1d. Multiplies width and height by `factor`. `&mut self` borrows the rectangle for writing.
    pub fn scale(&mut self, factor: f64) {
        todo!()
    }
}

/// A geometric shape. Each variant stores the data that only that shape needs.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

/// Exercise 2. Returns the area of `shape`. Use `match`; the compiler checks that every variant is handled.
///
/// A circle has area `PI * radius * radius` and a triangle has area `base * height / 2`.
pub fn area(shape: &Shape) -> f64 {
    todo!()
}

/// Exercise 3. Divides `a` by `b`, or returns `None` when `b` is zero.
///
/// `Option<T>` replaces `null`: the type tells the caller that a value may be missing.
pub fn safe_divide(a: i32, b: i32) -> Option<i32> {
    todo!()
}

/// Exercise 4. Returns the first even number in `numbers`, or `None` when there is none.
pub fn first_even(numbers: &[i32]) -> Option<i32> {
    todo!()
}

/// An instruction for a tiny stack machine.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Puts a number on top of the stack.
    Push(i32),
    /// Removes the number on top of the stack.
    Pop,
    /// Removes the two numbers on top of the stack and pushes their sum.
    Add,
}

/// Exercise 5. Runs `commands` in order, starting from an empty stack, and returns the final stack.
///
/// The bottom of the stack is the first element of the returned vector.
/// Returns `None` as soon as a command needs more numbers than the stack holds.
/// The `?` operator on an `Option` returns `None` from the function early.
pub fn run(commands: &[Command]) -> Option<Vec<i32>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn rectangle_stores_its_sides() {
        let rectangle = Rectangle::new(2.0, 3.0);
        assert_eq!((rectangle.width, rectangle.height), (2.0, 3.0));
    }

    #[test]
    fn rectangle_area() {
        assert_eq!(Rectangle::new(2.0, 3.0).area(), 6.0);
    }

    #[test]
    fn rectangle_with_equal_sides_is_a_square() {
        assert!(Rectangle::new(4.0, 4.0).is_square());
    }

    #[test]
    fn rectangle_with_different_sides_is_not_a_square() {
        assert!(!Rectangle::new(4.0, 5.0).is_square());
    }

    #[test]
    fn rectangle_scale_changes_both_sides() {
        let mut rectangle = Rectangle::new(2.0, 3.0);
        rectangle.scale(2.0);
        assert_eq!(rectangle, Rectangle::new(4.0, 6.0));
    }

    #[test]
    fn circle_area() {
        assert_close(area(&Shape::Circle { radius: 2.0 }), 4.0 * PI);
    }

    #[test]
    fn rectangle_shape_area() {
        assert_close(
            area(&Shape::Rectangle {
                width: 2.0,
                height: 5.0,
            }),
            10.0,
        );
    }

    #[test]
    fn triangle_area() {
        assert_close(
            area(&Shape::Triangle {
                base: 4.0,
                height: 3.0,
            }),
            6.0,
        );
    }

    #[test]
    fn divide_returns_the_quotient() {
        assert_eq!(safe_divide(7, 2), Some(3));
    }

    #[test]
    fn divide_by_zero_returns_none() {
        assert_eq!(safe_divide(7, 0), None);
    }

    #[test]
    fn first_even_skips_odd_numbers() {
        assert_eq!(first_even(&[1, 3, 4, 6]), Some(4));
    }

    #[test]
    fn first_even_without_even_numbers() {
        assert_eq!(first_even(&[1, 3, 5]), None);
    }

    #[test]
    fn first_even_of_empty_slice() {
        assert_eq!(first_even(&[]), None);
    }

    #[test]
    fn run_pushes_numbers_in_order() {
        let commands = [Command::Push(1), Command::Push(2)];
        assert_eq!(run(&commands), Some(vec![1, 2]));
    }

    #[test]
    fn run_add_replaces_two_numbers_by_their_sum() {
        let commands = [Command::Push(1), Command::Push(2), Command::Add];
        assert_eq!(run(&commands), Some(vec![3]));
    }

    #[test]
    fn run_pop_removes_the_top_number() {
        let commands = [Command::Push(1), Command::Push(2), Command::Pop];
        assert_eq!(run(&commands), Some(vec![1]));
    }

    #[test]
    fn run_pop_on_empty_stack_fails() {
        assert_eq!(run(&[Command::Pop]), None);
    }

    #[test]
    fn run_add_with_one_number_fails() {
        assert_eq!(run(&[Command::Push(1), Command::Add]), None);
    }

    #[test]
    fn run_without_commands_gives_empty_stack() {
        assert_eq!(run(&[]), Some(vec![]));
    }
}
