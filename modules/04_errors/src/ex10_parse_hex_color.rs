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
/// Each pair must be two hexadecimal digits, and the length is checked before the digits.
pub fn parse_hex_color(text: &str) -> Result<Color, ColorError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn color_from_hex_text() {
        assert_eq!(
            parse_hex_color("#ff8800"),
            Ok(Color {
                red: 255,
                green: 136,
                blue: 0
            })
        );
    }

    #[test_guard::test]
    fn upper_case_digits_are_accepted() {
        assert_eq!(
            parse_hex_color("#0A0B0C"),
            Ok(Color {
                red: 10,
                green: 11,
                blue: 12
            })
        );
    }

    #[test_guard::test]
    fn color_without_hash_is_rejected() {
        assert_eq!(parse_hex_color("ff8800"), Err(ColorError::Format));
    }

    #[test_guard::test]
    fn color_of_wrong_length_is_rejected() {
        assert_eq!(parse_hex_color("#fff"), Err(ColorError::Format));
    }

    #[test_guard::test]
    fn color_with_non_ascii_text_is_rejected() {
        assert_eq!(parse_hex_color("#ffé88"), Err(ColorError::Format));
    }

    #[test_guard::test]
    fn color_with_bad_digit_is_rejected() {
        assert_eq!(parse_hex_color("#ff88zz"), Err(ColorError::Digit));
    }

    #[test_guard::test]
    fn color_black_and_white() {
        assert_eq!(
            parse_hex_color("#000000"),
            Ok(Color {
                red: 0,
                green: 0,
                blue: 0
            })
        );
        assert_eq!(
            parse_hex_color("#ffffff"),
            Ok(Color {
                red: 255,
                green: 255,
                blue: 255
            })
        );
        assert_eq!(
            parse_hex_color("#FFFFFF"),
            Ok(Color {
                red: 255,
                green: 255,
                blue: 255
            })
        );
    }

    #[test_guard::test]
    fn color_channels_are_in_red_green_blue_order() {
        assert_eq!(
            parse_hex_color("#123456"),
            Ok(Color {
                red: 0x12,
                green: 0x34,
                blue: 0x56
            })
        );
        assert_eq!(
            parse_hex_color("#ff0000"),
            Ok(Color {
                red: 255,
                green: 0,
                blue: 0
            })
        );
        assert_eq!(
            parse_hex_color("#00ff00"),
            Ok(Color {
                red: 0,
                green: 255,
                blue: 0
            })
        );
        assert_eq!(
            parse_hex_color("#0000ff"),
            Ok(Color {
                red: 0,
                green: 0,
                blue: 255
            })
        );
    }

    #[test_guard::test]
    fn color_accepts_mixed_case_digits() {
        assert_eq!(
            parse_hex_color("#aBcDeF"),
            Ok(Color {
                red: 0xab,
                green: 0xcd,
                blue: 0xef
            })
        );
    }

    #[test_guard::test]
    fn color_rejects_text_without_hash_or_empty() {
        for text in ["", "ff8800", "ff8800#", "00ff00 ", "x123456"] {
            assert_eq!(
                parse_hex_color(text),
                Err(ColorError::Format),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn color_rejects_wrong_number_of_digits() {
        for text in [
            "#",
            "#f",
            "#ff88",
            "#ff880",
            "#ff88000",
            "#ff8800ff",
            "##ff88",
            "##ff8800",
        ] {
            assert_eq!(
                parse_hex_color(text),
                Err(ColorError::Format),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn color_with_multibyte_characters_is_a_format_error_without_panic() {
        for text in [
            "#ffé88",
            "#ééé",
            "#12345é",
            "#éfffff",
            "#fffffé",
            "#日本語日本語",
            "#ff88🙂",
            "é#ff8800",
            "#ff\u{301}880",
        ] {
            assert_eq!(
                parse_hex_color(text),
                Err(ColorError::Format),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn color_rejects_a_bad_digit_in_any_pair() {
        for text in [
            "#zz0000", "#00zz00", "#0000zz", "#0g0000", "#000g00", "#00000g",
        ] {
            assert_eq!(
                parse_hex_color(text),
                Err(ColorError::Digit),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn color_rejects_signs_and_spaces_inside_a_pair() {
        for text in ["#+f0000", "#00-100", "#ff 800", "#+f+f+f", "# 00000"] {
            assert_eq!(
                parse_hex_color(text),
                Err(ColorError::Digit),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn color_checks_the_length_before_the_digits() {
        assert_eq!(parse_hex_color("#zz"), Err(ColorError::Format));
        assert_eq!(parse_hex_color("#zzzzzzz"), Err(ColorError::Format));
    }
}
