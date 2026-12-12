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
/// Review of module 2: the key and the value are slices of `line`, not new strings.
pub fn parse_key_value(line: &str) -> Result<(&str, &str), KeyValueError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_and_value_are_trimmed() {
        assert_eq!(parse_key_value(" name = Ada "), Ok(("name", "Ada")));
    }

    #[test]
    fn value_may_contain_equals() {
        assert_eq!(parse_key_value("formula=a=b"), Ok(("formula", "a=b")));
    }

    #[test]
    fn value_may_be_empty() {
        assert_eq!(parse_key_value("empty="), Ok(("empty", "")));
    }

    #[test]
    fn line_without_equals_is_rejected() {
        assert_eq!(parse_key_value("name"), Err(KeyValueError::MissingEquals));
    }

    #[test]
    fn empty_key_is_rejected() {
        assert_eq!(parse_key_value(" = Ada"), Err(KeyValueError::EmptyKey));
    }
}
