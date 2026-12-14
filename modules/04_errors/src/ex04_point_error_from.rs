use std::num::ParseIntError;

/// The reasons why a text is not a valid point.
#[derive(Debug, PartialEq)]
pub enum PointError {
    /// The text has no comma.
    Format,
    /// One of the coordinates is not an integer. It holds the underlying error.
    Number(ParseIntError),
}

/// Exercise 4. Converts a `ParseIntError` into `PointError::Number`.
impl From<ParseIntError> for PointError {
    fn from(error: ParseIntError) -> Self {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn conversion_wraps_the_parse_error() {
        let error = "x".parse::<i32>().unwrap_err();
        assert_eq!(PointError::from(error.clone()), PointError::Number(error));
    }

    #[test_guard::test]
    fn conversion_keeps_each_kind_of_parse_error() {
        let errors = [
            "".parse::<i32>().unwrap_err(),
            "x".parse::<i32>().unwrap_err(),
            "99999999999".parse::<i32>().unwrap_err(),
            "-99999999999".parse::<i32>().unwrap_err(),
        ];
        for error in errors {
            assert_eq!(PointError::from(error.clone()), PointError::Number(error));
        }
    }

    #[test_guard::test]
    fn conversion_is_not_the_format_error() {
        let error = "x".parse::<i32>().unwrap_err();
        assert_ne!(PointError::from(error), PointError::Format);
    }

    #[test_guard::test]
    fn conversion_is_usable_through_the_question_mark() {
        fn parse(text: &str) -> Result<i32, PointError> {
            Ok(text.parse::<i32>()?)
        }
        let expected = "q".parse::<i32>().unwrap_err();
        assert_eq!(
            (parse("7"), parse("q")),
            (Ok(7), Err(PointError::Number(expected)))
        );
    }
}
