use crate::PointError;

/// Exercise 5. Parses a point written as `"x,y"`, for example `"3,4"` or `" -1 , 5 "`.
///
/// Return `PointError::Format` when there is no comma. Use `split_once(',')` and the `?` operator.
/// `Option::ok_or` turns a missing value into an error.
pub fn parse_point(text: &str) -> Result<(i32, i32), PointError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_from_plain_text() {
        assert_eq!(parse_point("3,4"), Ok((3, 4)));
    }

    #[test]
    fn point_ignores_spaces_and_accepts_negatives() {
        assert_eq!(parse_point(" -1 , 5 "), Ok((-1, 5)));
    }

    #[test]
    fn point_without_comma() {
        assert_eq!(parse_point("3 4"), Err(PointError::Format));
    }

    #[test]
    fn point_with_invalid_coordinate() {
        assert!(matches!(parse_point("3,x"), Err(PointError::Number(_))));
    }
}
