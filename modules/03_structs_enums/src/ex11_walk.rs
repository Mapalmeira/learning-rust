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
pub fn walk(path: &str) -> Option<(i32, i32)> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn directions_are_parsed() {
        assert_eq!(
            (
                parse_direction('N'),
                parse_direction('W'),
                parse_direction('x')
            ),
            (Some(Direction::North), Some(Direction::West), None)
        );
    }

    #[test_guard::test]
    fn walk_follows_the_path() {
        assert_eq!(walk("NNEESW"), Some((1, 1)));
    }

    #[test_guard::test]
    fn empty_walk_stays_at_the_origin() {
        assert_eq!(walk(""), Some((0, 0)));
    }

    #[test_guard::test]
    fn walk_with_an_unknown_step_fails() {
        assert_eq!(walk("NX"), None);
    }

    #[test_guard::test]
    fn every_direction_letter_is_parsed() {
        let parsed = ['N', 'S', 'E', 'W'].map(parse_direction);
        assert!(matches!(
            parsed,
            [
                Some(Direction::North),
                Some(Direction::South),
                Some(Direction::East),
                Some(Direction::West)
            ]
        ));
    }

    #[test_guard::test]
    fn lowercase_letters_are_not_directions() {
        for c in ['n', 's', 'e', 'w'] {
            assert_eq!(parse_direction(c), None, "parse_direction({c:?})");
        }
    }

    #[test_guard::test]
    fn other_characters_are_not_directions() {
        for c in [' ', '0', '\n', 'X', 'é', '北'] {
            assert_eq!(parse_direction(c), None, "parse_direction({c:?})");
        }
    }

    #[test_guard::test]
    fn walk_one_step_in_each_direction() {
        let cases = [("N", (0, 1)), ("S", (0, -1)), ("E", (1, 0)), ("W", (-1, 0))];
        for (path, expected) in cases {
            assert_eq!(walk(path), Some(expected), "walk({path:?})");
        }
    }

    #[test_guard::test]
    fn walk_opposite_steps_cancel_out() {
        assert_eq!(walk("NSEW"), Some((0, 0)));
        assert_eq!(walk("WWEE"), Some((0, 0)));
    }

    #[test_guard::test]
    fn walk_reaches_negative_coordinates() {
        assert_eq!(walk("SSWWW"), Some((-3, -2)));
    }

    #[test_guard::test]
    fn walk_repeats_one_direction() {
        assert_eq!(walk("EEEEE"), Some((5, 0)));
    }

    #[test_guard::test]
    fn walk_fails_on_an_unknown_step_anywhere() {
        for path in ["XN", "NXE", "NNX", "N E", "n", "NÉ", "N北"] {
            assert_eq!(walk(path), None, "walk({path:?})");
        }
    }

    #[test_guard::test]
    fn walk_of_only_unknown_characters_fails() {
        assert_eq!(walk(" "), None);
    }
}
