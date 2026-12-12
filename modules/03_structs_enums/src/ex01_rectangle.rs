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

#[cfg(test)]
mod tests {
    use super::*;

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
}
