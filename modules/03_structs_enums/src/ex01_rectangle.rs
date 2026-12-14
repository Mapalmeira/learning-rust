/// A rectangle described by its width and height.
#[derive(Debug, Clone, PartialEq)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    /// Exercise 1a. Creates a rectangle with the given sides.
    pub fn new(width: f64, height: f64) -> Self {
        todo!()
    }

    /// Exercise 1b. Returns the area.
    pub fn area(&self) -> f64 {
        todo!()
    }

    /// Exercise 1c. Returns `true` when width and height are equal.
    pub fn is_square(&self) -> bool {
        todo!()
    }

    /// Exercise 1d. Multiplies width and height by `factor`.
    pub fn scale(&mut self, factor: f64) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn rectangle_stores_its_sides() {
        let rectangle = Rectangle::new(2.0, 3.0);
        assert_eq!((rectangle.width, rectangle.height), (2.0, 3.0));
    }

    #[test_guard::test]
    fn rectangle_area() {
        assert_eq!(Rectangle::new(2.0, 3.0).area(), 6.0);
    }

    #[test_guard::test]
    fn rectangle_with_equal_sides_is_a_square() {
        assert!(Rectangle::new(4.0, 4.0).is_square());
    }

    #[test_guard::test]
    fn rectangle_with_different_sides_is_not_a_square() {
        assert!(!Rectangle::new(4.0, 5.0).is_square());
    }

    #[test_guard::test]
    fn rectangle_scale_changes_both_sides() {
        let mut rectangle = Rectangle::new(2.0, 3.0);
        rectangle.scale(2.0);
        assert_eq!(rectangle, Rectangle::new(4.0, 6.0));
    }

    #[test_guard::test]
    fn rectangle_area_uses_width_and_height_in_order() {
        assert_eq!(Rectangle::new(2.0, 7.0).area(), 14.0);
        assert_eq!(Rectangle::new(7.0, 2.0).area(), 14.0);
    }

    #[test_guard::test]
    fn rectangle_area_of_a_degenerate_rectangle_is_zero() {
        assert_eq!(Rectangle::new(0.0, 5.0).area(), 0.0);
    }

    #[test_guard::test]
    fn rectangle_with_swapped_sides_is_not_a_square() {
        assert!(!Rectangle::new(2.0, 3.0).is_square());
        assert!(!Rectangle::new(3.0, 2.0).is_square());
    }

    #[test_guard::test]
    fn rectangle_with_nearly_equal_sides_is_not_a_square() {
        assert!(!Rectangle::new(1.0, 1.0 + f64::EPSILON).is_square());
    }

    #[test_guard::test]
    fn rectangle_scale_keeps_each_side_in_place() {
        let mut rectangle = Rectangle::new(2.0, 3.0);
        rectangle.scale(0.5);
        assert_eq!((rectangle.width, rectangle.height), (1.0, 1.5));
    }

    #[test_guard::test]
    fn rectangle_scale_accumulates_over_calls() {
        let mut rectangle = Rectangle::new(1.0, 2.0);
        rectangle.scale(3.0);
        rectangle.scale(2.0);
        assert_eq!((rectangle.width, rectangle.height), (6.0, 12.0));
    }

    #[test_guard::test]
    fn rectangle_scale_by_one_and_by_zero() {
        let mut rectangle = Rectangle::new(2.0, 3.0);
        rectangle.scale(1.0);
        assert_eq!((rectangle.width, rectangle.height), (2.0, 3.0));
        rectangle.scale(0.0);
        assert_eq!((rectangle.width, rectangle.height), (0.0, 0.0));
    }
}
