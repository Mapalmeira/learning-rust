use std::num::ParseIntError;

/// Exercise 18. Parses the comma-separated scores in `text`, such as `"10, 20,30"`.
///
/// Review of module 4: the first invalid score is returned as the error.
/// `collect` can build a `Result<Vec<_>, _>` from an iterator of `Result`s: it stops at the first `Err`.
/// An empty or blank text gives an empty list.
pub fn parse_scores(text: &str) -> Result<Vec<u32>, ParseIntError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_are_parsed() {
        assert_eq!(parse_scores("10, 20,30"), Ok(vec![10, 20, 30]));
    }

    #[test]
    fn blank_text_has_no_scores() {
        assert_eq!(parse_scores("  "), Ok(vec![]));
    }

    #[test]
    fn invalid_score_is_an_error() {
        assert!(parse_scores("10, ten, 30").is_err());
    }

    #[test]
    fn empty_score_between_commas_is_an_error() {
        assert!(parse_scores("10,,30").is_err());
    }
}
