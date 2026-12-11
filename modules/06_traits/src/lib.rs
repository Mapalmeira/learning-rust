//! Module 6: generics and traits.
//!
//! Replace each `todo!()` with a working implementation.
//! Run the tests of this module with `cargo test -p traits`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

use std::ops::{Add, Mul};

/// Exercise 1. Returns the largest element of `items`, or `None` when `items` is empty.
///
/// The bounds say what `T` must support: `PartialOrd` for `>` and `Copy` to return an element by value.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    todo!()
}

/// Something that can introduce itself.
///
/// `describe` has a default implementation built on `name`. Implementors may override it.
pub trait Describe {
    fn name(&self) -> String;

    fn describe(&self) -> String {
        format!("This is {}.", self.name())
    }
}

pub struct Dog;

pub struct Cat {
    pub lives: u8,
}

/// Exercise 2a. A dog is named `"a dog"` and keeps the default description.
impl Describe for Dog {
    fn name(&self) -> String {
        todo!()
    }
}

/// Exercise 2b. A cat is named `"a cat"` and overrides `describe` with `"A cat with <lives> lives."`.
impl Describe for Cat {
    fn name(&self) -> String {
        todo!()
    }

    fn describe(&self) -> String {
        todo!()
    }
}

/// A shape with an area.
pub trait Area {
    fn area(&self) -> f64;
}

pub struct Square {
    pub side: f64,
}

pub struct Circle {
    pub radius: f64,
}

/// Exercise 3a. The area of a square is `side * side`.
impl Area for Square {
    fn area(&self) -> f64 {
        todo!()
    }
}

/// Exercise 3b. The area of a circle is `PI * radius * radius`.
impl Area for Circle {
    fn area(&self) -> f64 {
        todo!()
    }
}

/// Exercise 3c. Adds up the areas of shapes of different types.
///
/// `Box<dyn Area>` is a trait object: the concrete type is looked up at run time, like a Java interface.
pub fn total_area(shapes: &[Box<dyn Area>]) -> f64 {
    todo!()
}

/// A two-dimensional vector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector2 {
    pub x: f64,
    pub y: f64,
}

/// Exercise 4a. `a + b` adds the coordinates one by one.
impl Add for Vector2 {
    type Output = Vector2;

    fn add(self, other: Vector2) -> Vector2 {
        todo!()
    }
}

/// Exercise 4b. `vector * k` multiplies both coordinates by the number `k`.
impl Mul<f64> for Vector2 {
    type Output = Vector2;

    fn mul(self, factor: f64) -> Vector2 {
        todo!()
    }
}

/// Exercise 5. A last-in, first-out stack that works for any element type.
#[derive(Debug)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    /// Creates an empty stack.
    pub fn new() -> Self {
        todo!()
    }

    /// Puts `item` on top of the stack.
    pub fn push(&mut self, item: T) {
        todo!()
    }

    /// Removes and returns the top item, or `None` when the stack is empty.
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }

    /// Returns a reference to the top item without removing it.
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }

    /// Returns the number of items.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` when the stack holds no item.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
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
    fn largest_of_integers() {
        assert_eq!(largest(&[3, 9, 4]), Some(9));
    }

    #[test]
    fn largest_of_floats() {
        assert_eq!(largest(&[1.5, -2.0, 0.5]), Some(1.5));
    }

    #[test]
    fn largest_of_chars() {
        assert_eq!(largest(&['a', 'z', 'm']), Some('z'));
    }

    #[test]
    fn largest_of_empty_slice() {
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test]
    fn dog_name() {
        assert_eq!(Dog.name(), "a dog");
    }

    #[test]
    fn dog_uses_the_default_description() {
        assert_eq!(Dog.describe(), "This is a dog.");
    }

    #[test]
    fn cat_name() {
        assert_eq!(Cat { lives: 9 }.name(), "a cat");
    }

    #[test]
    fn cat_overrides_the_description() {
        assert_eq!(Cat { lives: 9 }.describe(), "A cat with 9 lives.");
    }

    #[test]
    fn square_area() {
        assert_close(Square { side: 3.0 }.area(), 9.0);
    }

    #[test]
    fn circle_area() {
        assert_close(Circle { radius: 1.0 }.area(), std::f64::consts::PI);
    }

    #[test]
    fn total_area_of_mixed_shapes() {
        let shapes: Vec<Box<dyn Area>> = vec![
            Box::new(Square { side: 2.0 }),
            Box::new(Circle { radius: 1.0 }),
        ];
        assert_close(total_area(&shapes), 4.0 + std::f64::consts::PI);
    }

    #[test]
    fn total_area_of_no_shapes() {
        assert_close(total_area(&[]), 0.0);
    }

    #[test]
    fn vectors_add_coordinatewise() {
        let sum = Vector2 { x: 1.0, y: 2.0 } + Vector2 { x: 3.0, y: 4.0 };
        assert_eq!(sum, Vector2 { x: 4.0, y: 6.0 });
    }

    #[test]
    fn vector_scales_by_a_number() {
        let scaled = Vector2 { x: 1.0, y: -2.0 } * 3.0;
        assert_eq!(scaled, Vector2 { x: 3.0, y: -6.0 });
    }

    #[test]
    fn new_stack_is_empty() {
        let stack: Stack<i32> = Stack::new();
        assert!(stack.is_empty());
    }

    #[test]
    fn stack_pops_in_reverse_order() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);
        assert_eq!(
            (stack.pop(), stack.pop(), stack.pop()),
            (Some(2), Some(1), None)
        );
    }

    #[test]
    fn stack_peek_does_not_remove() {
        let mut stack = Stack::new();
        stack.push("a");
        assert_eq!((stack.peek(), stack.len()), (Some(&"a"), 1));
    }

    #[test]
    fn stack_holds_owned_strings() {
        let mut stack = Stack::new();
        stack.push(String::from("hello"));
        assert_eq!(stack.pop(), Some(String::from("hello")));
    }
}
