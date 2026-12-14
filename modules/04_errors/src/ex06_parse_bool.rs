/// Exercise 6. Parses a yes/no answer, ignoring case and surrounding spaces.
///
/// `"yes"`, `"y"` and `"true"` give `Ok(true)`; `"no"`, `"n"` and `"false"` give `Ok(false)`.
/// Anything else gives `Err` with the message `expected yes or no, got '<text>'`, where `<text>` is the trimmed input.
pub fn parse_bool(text: &str) -> Result<bool, String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn yes_answers() {
        assert_eq!(
            (parse_bool("yes"), parse_bool(" Y "), parse_bool("TRUE")),
            (Ok(true), Ok(true), Ok(true))
        );
    }

    #[test_guard::test]
    fn no_answers() {
        assert_eq!(
            (parse_bool("No"), parse_bool("false")),
            (Ok(false), Ok(false))
        );
    }

    #[test_guard::test]
    fn other_text_is_an_error() {
        assert_eq!(
            parse_bool("  maybe "),
            Err("expected yes or no, got 'maybe'".to_string())
        );
    }

    #[test_guard::test]
    fn every_accepted_word_in_any_case() {
        let yes = [
            "yes", "Yes", "YES", "yEs", "y", "Y", "true", "True", "TRUE", "tRuE",
        ];
        let no = [
            "no", "No", "NO", "nO", "n", "N", "false", "False", "FALSE", "fAlSe",
        ];
        for text in yes {
            assert_eq!(parse_bool(text), Ok(true), "input {text:?}");
        }
        for text in no {
            assert_eq!(parse_bool(text), Ok(false), "input {text:?}");
        }
    }

    #[test_guard::test]
    fn answers_are_trimmed_before_matching() {
        assert_eq!(parse_bool("   no"), Ok(false));
        assert_eq!(parse_bool("yes   "), Ok(true));
        assert_eq!(parse_bool("  false  "), Ok(false));
    }

    #[test_guard::test]
    fn error_message_keeps_the_case_of_the_input() {
        assert_eq!(
            parse_bool(" Maybe "),
            Err("expected yes or no, got 'Maybe'".to_string())
        );
    }

    #[test_guard::test]
    fn empty_text_is_an_error() {
        assert_eq!(
            parse_bool(""),
            Err("expected yes or no, got ''".to_string())
        );
    }

    #[test_guard::test]
    fn whitespace_only_text_is_an_error_with_empty_text() {
        assert_eq!(
            parse_bool("   "),
            Err("expected yes or no, got ''".to_string())
        );
    }

    #[test_guard::test]
    fn near_misses_are_errors() {
        for text in [
            "ye",
            "yess",
            "yes please",
            "y es",
            "t",
            "f",
            "1",
            "0",
            "nope",
            "tru",
            "nn",
            "yy",
        ] {
            assert_eq!(
                parse_bool(text),
                Err(format!("expected yes or no, got '{text}'")),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn error_message_shows_non_ascii_text_unchanged() {
        assert_eq!(
            parse_bool(" sí "),
            Err("expected yes or no, got 'sí'".to_string())
        );
    }
}
