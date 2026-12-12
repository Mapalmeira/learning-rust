use std::fmt;

/// A point in the plane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Exercise 7a. Prints a point as `(x, y)`, for example `(3, -4)`.
///
/// Review of module 4: `Display` is a trait like any other; implementing it also gives `to_string()`.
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
///
/// Because `Point` implements `Display`, a generic helper could print any list; here,
/// map each point to its text with `to_string`, collect into a `Vec<String>` and `join` with `", "`.
pub fn format_points(points: &[Point]) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_is_printed_with_parentheses() {
        assert_eq!(Point { x: 3, y: -4 }.to_string(), "(3, -4)");
    }

    #[test]
    fn point_from_a_tuple() {
        let point: Point = (1, 2).into();
        assert_eq!(point, Point { x: 1, y: 2 });
    }

    #[test]
    fn list_of_points_is_printed() {
        let points = [Point::from((1, 2)), Point::from((3, 4))];
        assert_eq!(format_points(&points), "[(1, 2), (3, 4)]");
    }

    #[test]
    fn empty_list_of_points() {
        assert_eq!(format_points(&[]), "[]");
    }
}
