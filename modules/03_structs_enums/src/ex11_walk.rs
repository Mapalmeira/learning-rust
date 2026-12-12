/// One step on a grid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

/// Exercise 11a. Converts `'N'`, `'S'`, `'E'` or `'W'` into a direction. Any other character gives `None`.
pub fn parse_direction(c: char) -> Option<Direction> {
    todo!()
}

/// Exercise 11b. Follows `path` from `(0, 0)` and returns the final position `(x, y)`.
///
/// North adds 1 to `y`, south subtracts 1, east adds 1 to `x` and west subtracts 1.
/// Returns `None` when the path contains a character that is not a direction.
/// Use `parse_direction(c)?` inside the loop, as in exercise 5.
pub fn walk(path: &str) -> Option<(i32, i32)> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directions_are_parsed() {
        assert_eq!(
            (parse_direction('N'), parse_direction('W'), parse_direction('x')),
            (Some(Direction::North), Some(Direction::West), None)
        );
    }

    #[test]
    fn walk_follows_the_path() {
        assert_eq!(walk("NNEESW"), Some((1, 1)));
    }

    #[test]
    fn empty_walk_stays_at_the_origin() {
        assert_eq!(walk(""), Some((0, 0)));
    }

    #[test]
    fn walk_with_an_unknown_step_fails() {
        assert_eq!(walk("NX"), None);
    }
}
