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
    /// The distance fits in a `u32`.
    pub fn manhattan_distance(&self, other: &Point) -> u32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn origin_is_zero_zero() {
        assert_eq!(Point::origin(), Point { x: 0, y: 0 });
    }

    #[test_guard::test]
    fn translate_moves_the_point() {
        let mut point = Point::origin();
        point.translate(3, -2);
        point.translate(1, 1);
        assert_eq!(point, Point { x: 4, y: -1 });
    }

    #[test_guard::test]
    fn manhattan_distance_adds_both_axes() {
        let a = Point { x: 1, y: 2 };
        let b = Point { x: -2, y: 6 };
        assert_eq!((a.manhattan_distance(&b), b.manhattan_distance(&a)), (7, 7));
    }

    #[test_guard::test]
    fn manhattan_distance_to_itself_is_zero() {
        let a = Point { x: 5, y: 5 };
        assert_eq!(a.manhattan_distance(&a), 0);
    }

    #[test_guard::test]
    fn translate_by_zero_keeps_the_point() {
        let mut point = Point { x: 3, y: -4 };
        point.translate(0, 0);
        assert_eq!(point, Point { x: 3, y: -4 });
    }

    #[test_guard::test]
    fn translate_applies_each_offset_to_its_own_axis() {
        let mut point = Point { x: 10, y: 20 };
        point.translate(1, 0);
        assert_eq!(point, Point { x: 11, y: 20 });
        point.translate(0, -5);
        assert_eq!(point, Point { x: 11, y: 15 });
    }

    #[test_guard::test]
    fn translate_reaches_the_limits_of_i32() {
        let mut point = Point {
            x: i32::MAX - 1,
            y: i32::MIN + 1,
        };
        point.translate(1, -1);
        assert_eq!(
            point,
            Point {
                x: i32::MAX,
                y: i32::MIN
            }
        );
    }

    #[test_guard::test]
    fn origin_points_are_independent_values() {
        let mut moved = Point::origin();
        moved.translate(1, 1);
        assert_eq!(Point::origin(), Point { x: 0, y: 0 });
    }

    #[test_guard::test]
    fn manhattan_distance_along_one_axis() {
        let a = Point { x: 0, y: 5 };
        assert_eq!(a.manhattan_distance(&Point { x: 0, y: -3 }), 8);
        assert_eq!(a.manhattan_distance(&Point { x: 4, y: 5 }), 4);
    }

    #[test_guard::test]
    fn manhattan_distance_is_the_sum_not_the_difference_of_the_axes() {
        let a = Point { x: 0, y: 0 };
        let b = Point { x: 3, y: -3 };
        assert_eq!((a.manhattan_distance(&b), b.manhattan_distance(&a)), (6, 6));
    }

    #[test_guard::test]
    fn manhattan_distance_in_the_negative_quadrant() {
        let a = Point { x: -1, y: -2 };
        let b = Point { x: -4, y: -10 };
        assert_eq!(
            (a.manhattan_distance(&b), b.manhattan_distance(&a)),
            (11, 11)
        );
    }

    #[test_guard::test]
    fn manhattan_distance_across_the_whole_range_of_i32() {
        let low = Point { x: i32::MIN, y: 0 };
        let high = Point { x: i32::MAX, y: 0 };
        assert_eq!(low.manhattan_distance(&high), u32::MAX);
        assert_eq!(high.manhattan_distance(&low), u32::MAX);
    }
}
