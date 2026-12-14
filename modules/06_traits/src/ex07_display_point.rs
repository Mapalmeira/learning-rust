use std::fmt;

/// A point in the plane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Exercise 7a. Prints a point as `(x, y)`, for example `(3, -4)`.
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Exercise 7b. Builds a point from a tuple, so that `Point::from((1, 2))` and `(1, 2).into()` work.
impl From<(i32, i32)> for Point {
    fn from((x, y): (i32, i32)) -> Self {
        todo!()
    }
}

/// Exercise 7c. Prints a list of points as `[(1, 2), (3, 4)]`.
pub fn format_points(points: &[Point]) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn point_is_printed_with_parentheses() {
        assert_eq!(Point { x: 3, y: -4 }.to_string(), "(3, -4)");
    }

    #[test_guard::test]
    fn point_from_a_tuple() {
        let point: Point = (1, 2).into();
        assert_eq!(point, Point { x: 1, y: 2 });
    }

    #[test_guard::test]
    fn list_of_points_is_printed() {
        let points = [Point::from((1, 2)), Point::from((3, 4))];
        assert_eq!(format_points(&points), "[(1, 2), (3, 4)]");
    }

    #[test_guard::test]
    fn empty_list_of_points() {
        assert_eq!(format_points(&[]), "[]");
    }

    #[test_guard::test]
    fn point_display_for_several_values() {
        let cases = [
            ((0, 0), "(0, 0)"),
            ((1, 2), "(1, 2)"),
            ((-1, -2), "(-1, -2)"),
            ((-5, 6), "(-5, 6)"),
            ((10, 200), "(10, 200)"),
            ((i32::MAX, i32::MIN), "(2147483647, -2147483648)"),
        ];
        for ((x, y), expected) in cases {
            assert_eq!(Point { x, y }.to_string(), expected, "point ({x}, {y})");
        }
    }

    #[test_guard::test]
    fn point_display_works_inside_format_strings() {
        let point = Point { x: 1, y: 2 };
        assert_eq!(format!("at {point}!"), "at (1, 2)!");
        assert_eq!(format!("{}", point), "(1, 2)");
    }

    #[test_guard::test]
    fn point_from_a_tuple_keeps_the_order_of_the_coordinates() {
        let point = Point::from((7, -9));
        assert_eq!((point.x, point.y), (7, -9));
    }

    #[test_guard::test]
    fn point_from_a_tuple_with_extreme_values() {
        let point: Point = (i32::MIN, i32::MAX).into();
        assert_eq!(
            point,
            Point {
                x: i32::MIN,
                y: i32::MAX
            }
        );
    }

    #[test_guard::test]
    fn list_with_a_single_point_has_no_separator() {
        assert_eq!(format_points(&[Point { x: 1, y: 2 }]), "[(1, 2)]");
    }

    #[test_guard::test]
    fn list_of_three_points_separates_them_with_comma_and_space() {
        let points = [
            Point::from((1, 2)),
            Point::from((-3, 4)),
            Point::from((0, 0)),
        ];
        assert_eq!(format_points(&points), "[(1, 2), (-3, 4), (0, 0)]");
    }

    #[test_guard::test]
    fn list_keeps_the_order_of_the_points() {
        let points = [Point::from((3, 4)), Point::from((1, 2))];
        assert_eq!(format_points(&points), "[(3, 4), (1, 2)]");
    }

    #[test_guard::test]
    fn list_repeats_equal_points() {
        let p = Point { x: 1, y: 1 };
        assert_eq!(format_points(&[p, p]), "[(1, 1), (1, 1)]");
    }
}
