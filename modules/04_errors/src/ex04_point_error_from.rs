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
///
/// With this impl in place, `?` converts the error automatically inside `parse_point`.
impl From<ParseIntError> for PointError {
    fn from(error: ParseIntError) -> Self {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversion_wraps_the_parse_error() {
        let error = "x".parse::<i32>().unwrap_err();
        assert_eq!(PointError::from(error.clone()), PointError::Number(error));
    }
}
