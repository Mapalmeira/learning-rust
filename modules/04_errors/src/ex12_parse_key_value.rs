/// Why a `key=value` line is invalid.
#[derive(Debug, PartialEq)]
pub enum KeyValueError {
    /// The line has no `=`.
    MissingEquals,
    /// The key before the `=` is empty after trimming.
    EmptyKey,
}

/// Exercise 12. Splits a line such as `"name = Ada"` into its trimmed key and value.
///
/// Only the first `=` separates; the value may contain more of them. The value may be empty.
pub fn parse_key_value(line: &str) -> Result<(&str, &str), KeyValueError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn key_and_value_are_trimmed() {
        assert_eq!(parse_key_value(" name = Ada "), Ok(("name", "Ada")));
    }

    #[test_guard::test]
    fn value_may_contain_equals() {
        assert_eq!(parse_key_value("formula=a=b"), Ok(("formula", "a=b")));
    }

    #[test_guard::test]
    fn value_may_be_empty() {
        assert_eq!(parse_key_value("empty="), Ok(("empty", "")));
    }

    #[test_guard::test]
    fn line_without_equals_is_rejected() {
        assert_eq!(parse_key_value("name"), Err(KeyValueError::MissingEquals));
    }

    #[test_guard::test]
    fn empty_key_is_rejected() {
        assert_eq!(parse_key_value(" = Ada"), Err(KeyValueError::EmptyKey));
    }

    #[test_guard::test]
    fn plain_pair_without_spaces() {
        assert_eq!(parse_key_value("a=b"), Ok(("a", "b")));
    }

    #[test_guard::test]
    fn spaces_inside_key_and_value_are_kept() {
        assert_eq!(
            parse_key_value("first name = Ada  Lovelace"),
            Ok(("first name", "Ada  Lovelace"))
        );
    }

    #[test_guard::test]
    fn only_the_first_equals_separates() {
        assert_eq!(parse_key_value("a=b=c=d"), Ok(("a", "b=c=d")));
        assert_eq!(parse_key_value("a==b"), Ok(("a", "=b")));
        assert_eq!(parse_key_value("a = = b"), Ok(("a", "= b")));
    }

    #[test_guard::test]
    fn empty_value_with_spaces_is_empty() {
        assert_eq!(parse_key_value("key =   "), Ok(("key", "")));
    }

    #[test_guard::test]
    fn empty_text_has_no_equals() {
        assert_eq!(parse_key_value(""), Err(KeyValueError::MissingEquals));
        assert_eq!(parse_key_value("   "), Err(KeyValueError::MissingEquals));
    }

    #[test_guard::test]
    fn missing_equals_wins_for_a_line_with_only_spaces_and_text() {
        assert_eq!(
            parse_key_value("  name Ada "),
            Err(KeyValueError::MissingEquals)
        );
    }

    #[test_guard::test]
    fn empty_key_with_any_value_is_rejected() {
        for line in ["=", "=value", "   =value", "= a=b", "=="] {
            assert_eq!(
                parse_key_value(line),
                Err(KeyValueError::EmptyKey),
                "input {line:?}"
            );
        }
    }

    #[test_guard::test]
    fn non_ascii_text_is_kept_whole() {
        assert_eq!(parse_key_value(" clé = vâleur é "), Ok(("clé", "vâleur é")));
        assert_eq!(parse_key_value("名前=ア"), Ok(("名前", "ア")));
    }
}
