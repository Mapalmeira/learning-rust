/// A point on a grid with integer coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    /// Exercise 6a. Returns the point `(0, 0)`.
    pub fn origin() -> Self {
        todo!()
    }

    /// Exercise 6b. Moves the point by `dx` horizontally and `dy` vertically.
    pub fn translate(&mut self, dx: i32, dy: i32) {
        todo!()
    }

    /// Exercise 6c. Returns the Manhattan distance to `other`: `|x1 - x2| + |y1 - y2|`.
    ///
    /// Review of module 1: `i32::abs` gives the absolute value, and the distance is never negative,
    /// so return it as a `u32` (`i32::unsigned_abs` avoids a cast).
    pub fn manhattan_distance(&self, other: &Point) -> u32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_is_zero_zero() {
        assert_eq!(Point::origin(), Point { x: 0, y: 0 });
    }

    #[test]
    fn translate_moves_the_point() {
        let mut point = Point::origin();
        point.translate(3, -2);
        point.translate(1, 1);
        assert_eq!(point, Point { x: 4, y: -1 });
    }

    #[test]
    fn manhattan_distance_adds_both_axes() {
        let a = Point { x: 1, y: 2 };
        let b = Point { x: -2, y: 6 };
        assert_eq!((a.manhattan_distance(&b), b.manhattan_distance(&a)), (7, 7));
    }

    #[test]
    fn manhattan_distance_to_itself_is_zero() {
        let a = Point { x: 5, y: 5 };
        assert_eq!(a.manhattan_distance(&a), 0);
    }
}
