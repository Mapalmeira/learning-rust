use std::num::ParseIntError;

/// Exercise 18. Parses the comma-separated scores in `text`, such as `"10, 20,30"`.
///
/// The first invalid score is returned as the error. An empty or blank text gives an empty list.
/// A comma with nothing before or after it, apart from spaces, leaves an empty score, which is invalid.
pub fn parse_scores(text: &str) -> Result<Vec<u32>, ParseIntError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::IntErrorKind;

    fn error_kind(text: &str) -> IntErrorKind {
        parse_scores(text).unwrap_err().kind().clone()
    }

    #[test_guard::test]
    fn scores_are_parsed() {
        assert_eq!(parse_scores("10, 20,30"), Ok(vec![10, 20, 30]));
    }

    #[test_guard::test]
    fn blank_text_has_no_scores() {
        assert_eq!(parse_scores("  "), Ok(vec![]));
    }

    #[test_guard::test]
    fn invalid_score_is_an_error() {
        assert!(parse_scores("10, ten, 30").is_err());
    }

    #[test_guard::test]
    fn empty_score_between_commas_is_an_error() {
        assert!(parse_scores("10,,30").is_err());
    }

    #[test_guard::test]
    fn empty_text_has_no_scores() {
        assert_eq!(parse_scores(""), Ok(vec![]));
    }

    #[test_guard::test]
    fn a_single_score() {
        assert_eq!(parse_scores("7"), Ok(vec![7]));
    }

    #[test_guard::test]
    fn spaces_around_every_score_are_ignored() {
        assert_eq!(parse_scores("  1 ,2  ,   3 "), Ok(vec![1, 2, 3]));
    }

    #[test_guard::test]
    fn zero_and_the_largest_score_are_valid() {
        assert_eq!(parse_scores("0,4294967295"), Ok(vec![0, u32::MAX]));
    }

    #[test_guard::test]
    fn scores_keep_their_order_and_duplicates() {
        assert_eq!(parse_scores("3,1,3"), Ok(vec![3, 1, 3]));
    }

    #[test_guard::test]
    fn a_text_score_is_an_invalid_digit_error() {
        assert_eq!(error_kind("10, ten, 30"), IntErrorKind::InvalidDigit);
    }

    #[test_guard::test]
    fn an_empty_score_is_an_empty_error() {
        assert_eq!(error_kind("10,,30"), IntErrorKind::Empty);
    }

    #[test_guard::test]
    fn a_blank_score_between_commas_is_an_empty_error() {
        assert_eq!(error_kind("10, ,30"), IntErrorKind::Empty);
    }

    #[test_guard::test]
    fn a_negative_score_is_an_invalid_digit_error() {
        assert_eq!(error_kind("5,-1"), IntErrorKind::InvalidDigit);
    }

    #[test_guard::test]
    fn a_score_above_the_u32_range_is_an_overflow_error() {
        assert_eq!(error_kind("4294967296"), IntErrorKind::PosOverflow);
    }

    #[test_guard::test]
    fn the_first_invalid_score_is_the_one_reported() {
        assert_eq!(error_kind("1,,x"), IntErrorKind::Empty);
        assert_eq!(error_kind("1,x,,"), IntErrorKind::InvalidDigit);
        assert_eq!(error_kind("x,99999999999"), IntErrorKind::InvalidDigit);
        assert_eq!(error_kind("99999999999,x"), IntErrorKind::PosOverflow);
    }

    #[test_guard::test]
    fn two_numbers_in_one_score_are_invalid() {
        assert_eq!(error_kind("1 2"), IntErrorKind::InvalidDigit);
    }

    #[test_guard::test]
    fn an_invalid_last_score_is_reported() {
        assert_eq!(error_kind("1,2,x"), IntErrorKind::InvalidDigit);
    }

    #[test_guard::test]
    fn an_invalid_first_score_is_reported() {
        assert_eq!(error_kind("x,1,2"), IntErrorKind::InvalidDigit);
    }

    #[test_guard::test]
    fn a_trailing_comma_leaves_an_empty_score() {
        assert_eq!(error_kind("10,20,"), IntErrorKind::Empty);
    }

    #[test_guard::test]
    fn a_leading_comma_leaves_an_empty_score() {
        assert_eq!(error_kind(",10"), IntErrorKind::Empty);
    }

    #[test_guard::test]
    fn a_lone_comma_is_not_an_empty_list() {
        assert_eq!(error_kind(","), IntErrorKind::Empty);
    }
}
