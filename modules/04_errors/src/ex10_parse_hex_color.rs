/// Why a text is not a valid colour.
#[derive(Debug, PartialEq)]
pub enum ColorError {
    /// The text does not start with `#` or does not have exactly six digits after it.
    Format,
    /// One of the pairs is not a hexadecimal number.
    Digit,
}

/// An RGB colour.
#[derive(Debug, PartialEq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

/// Exercise 10. Parses a colour written as `#rrggbb`, for example `"#ff8800"`.
///
/// A text that contains non-ASCII characters is a format error, and must never cause a panic.
pub fn parse_hex_color(text: &str) -> Result<Color, ColorError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_from_hex_text() {
        assert_eq!(
            parse_hex_color("#ff8800"),
            Ok(Color { red: 255, green: 136, blue: 0 })
        );
    }

    #[test]
    fn upper_case_digits_are_accepted() {
        assert_eq!(
            parse_hex_color("#0A0B0C"),
            Ok(Color { red: 10, green: 11, blue: 12 })
        );
    }

    #[test]
    fn color_without_hash_is_rejected() {
        assert_eq!(parse_hex_color("ff8800"), Err(ColorError::Format));
    }

    #[test]
    fn color_of_wrong_length_is_rejected() {
        assert_eq!(parse_hex_color("#fff"), Err(ColorError::Format));
    }

    #[test]
    fn color_with_non_ascii_text_is_rejected() {
        assert_eq!(parse_hex_color("#ffé88"), Err(ColorError::Format));
    }

    #[test]
    fn color_with_bad_digit_is_rejected() {
        assert_eq!(parse_hex_color("#ff88zz"), Err(ColorError::Digit));
    }
}
