use crate::PointError;

/// Exercise 5. Parses a point written as `"x,y"`, for example `"3,4"` or `" -1 , 5 "`.
///
/// Returns `PointError::Format` when there is no comma.
/// Only the first comma separates the coordinates, so `"3,4,5"` is a `Number` error.
/// The x coordinate is checked before the y coordinate: when both are invalid, the error is the one of x.
pub fn parse_point(text: &str) -> Result<(i32, i32), PointError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn point_from_plain_text() {
        assert_eq!(parse_point("3,4"), Ok((3, 4)));
    }

    #[test_guard::test]
    fn point_ignores_spaces_and_accepts_negatives() {
        assert_eq!(parse_point(" -1 , 5 "), Ok((-1, 5)));
    }

    #[test_guard::test]
    fn point_without_comma() {
        assert_eq!(parse_point("3 4"), Err(PointError::Format));
    }

    #[test_guard::test]
    fn point_with_invalid_coordinate() {
        assert!(matches!(parse_point("3,x"), Err(PointError::Number(_))));
    }

    fn number_error(text: &str) -> PointError {
        PointError::Number(text.parse::<i32>().unwrap_err())
    }

    #[test_guard::test]
    fn point_accepts_the_origin_and_zero_coordinates() {
        assert_eq!(parse_point("0,0"), Ok((0, 0)));
        assert_eq!(parse_point("0,7"), Ok((0, 7)));
    }

    #[test_guard::test]
    fn point_keeps_x_and_y_in_order() {
        assert_eq!(parse_point("1,2"), Ok((1, 2)));
        assert_eq!(parse_point("-10,20"), Ok((-10, 20)));
    }

    #[test_guard::test]
    fn point_accepts_the_limits_of_i32() {
        assert_eq!(
            parse_point("2147483647,-2147483648"),
            Ok((i32::MAX, i32::MIN))
        );
    }

    #[test_guard::test]
    fn point_rejects_coordinates_that_overflow_i32() {
        assert_eq!(parse_point("2147483648,0"), Err(number_error("2147483648")));
        assert_eq!(
            parse_point("0,-2147483649"),
            Err(number_error("-2147483649"))
        );
    }

    #[test_guard::test]
    fn point_without_comma_is_a_format_error_whatever_the_text() {
        for text in ["", "   ", "34", "x", "3;4", "3.4"] {
            assert_eq!(parse_point(text), Err(PointError::Format), "input {text:?}");
        }
    }

    #[test_guard::test]
    fn point_with_invalid_x_holds_the_parse_error() {
        assert_eq!(parse_point("x,4"), Err(number_error("x")));
    }

    #[test_guard::test]
    fn point_with_invalid_y_holds_the_parse_error() {
        assert_eq!(parse_point("3,x"), Err(number_error("x")));
    }

    #[test_guard::test]
    fn point_with_missing_coordinate_holds_the_empty_error() {
        assert_eq!(parse_point(",4"), Err(number_error("")));
        assert_eq!(parse_point("3,"), Err(number_error("")));
        assert_eq!(parse_point(" , "), Err(number_error("")));
    }

    #[test_guard::test]
    fn only_the_first_comma_separates_the_coordinates() {
        assert_eq!(parse_point("3,4,5"), Err(number_error("4,5")));
        assert_eq!(parse_point("1,2,"), Err(number_error("2,")));
        assert_eq!(parse_point("1,,2"), Err(number_error(",2")));
        assert_eq!(parse_point(",,"), Err(number_error("")));
    }

    #[test_guard::test]
    fn x_is_checked_before_y_when_both_are_invalid() {
        // x has an invalid digit, y overflows: the error is the one of x.
        assert_eq!(parse_point("x,99999999999"), Err(number_error("x")));
        // x overflows, y has an invalid digit: the error is the one of x.
        assert_eq!(
            parse_point("99999999999,y"),
            Err(number_error("99999999999"))
        );
        // x is empty, y has an invalid digit.
        assert_eq!(parse_point(",y"), Err(number_error("")));
    }

    #[test_guard::test]
    fn point_rejects_two_numbers_in_one_coordinate() {
        assert_eq!(parse_point("1 2,3"), Err(number_error("1 2")));
    }

    #[test_guard::test]
    fn point_rejects_non_ascii_coordinates() {
        assert!(matches!(parse_point("é,1"), Err(PointError::Number(_))));
        assert!(matches!(parse_point("１,2"), Err(PointError::Number(_))));
    }
}
