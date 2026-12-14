/// Why a temperature text is invalid.
#[derive(Debug, PartialEq)]
pub enum TemperatureError {
    /// The text does not end in `C` or `F`.
    MissingUnit,
    /// The part before the unit is not a number.
    BadNumber,
}

/// Exercise 8. Parses a temperature such as `"21.5C"` or `"-40F"` and returns it in degrees Celsius.
///
/// The unit is the last character, upper or lower case. Surrounding spaces are ignored.
/// A Fahrenheit temperature converts with `c = (f - 32) * 5 / 9`.
/// The number must directly precede the unit: `"21.5 C"` is a `BadNumber` error. A leading `+` is accepted.
pub fn parse_temperature(text: &str) -> Result<f64, TemperatureError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    fn assert_celsius(text: &str, expected: f64) {
        match parse_temperature(text) {
            Ok(got) => assert!(
                close(got, expected),
                "input {text:?}: got {got}, expected {expected}"
            ),
            Err(error) => panic!("input {text:?}: unexpected error {error:?}"),
        }
    }

    #[test_guard::test]
    fn celsius_is_returned_as_is() {
        assert_celsius("21.5C", 21.5);
    }

    #[test_guard::test]
    fn fahrenheit_is_converted() {
        assert_celsius(" 212f ", 100.0);
    }

    #[test_guard::test]
    fn negative_temperatures_are_accepted() {
        assert_celsius("-40F", -40.0);
    }

    #[test_guard::test]
    fn missing_unit_is_an_error() {
        assert_eq!(parse_temperature("21"), Err(TemperatureError::MissingUnit));
    }

    #[test_guard::test]
    fn bad_number_is_an_error() {
        assert_eq!(parse_temperature("warmC"), Err(TemperatureError::BadNumber));
    }

    #[test_guard::test]
    fn celsius_zero_and_negative_values() {
        assert_celsius("0C", 0.0);
        assert_celsius("-0.5C", -0.5);
        assert_celsius("-273.15C", -273.15);
    }

    #[test_guard::test]
    fn unit_letter_may_be_lower_case() {
        assert_celsius("21.5c", 21.5);
        assert_celsius("32f", 0.0);
    }

    #[test_guard::test]
    fn freezing_and_boiling_point_in_fahrenheit() {
        assert_celsius("32F", 0.0);
        assert_celsius("212F", 100.0);
    }

    #[test_guard::test]
    fn fahrenheit_below_and_above_freezing() {
        let cases = [
            ("0F", -17.777777777777779),
            ("98.6F", 37.0),
            ("-459.67F", -273.15),
            ("50F", 10.0),
        ];
        for (text, expected) in cases {
            let got = parse_temperature(text).unwrap();
            assert!(
                close(got, expected),
                "{text}: got {got}, expected {expected}"
            );
        }
    }

    #[test_guard::test]
    fn fahrenheit_uses_the_scale_factor_five_ninths() {
        let got = parse_temperature("100F").unwrap();
        assert!(close(got, 37.77777777777778), "got {got}");
    }

    #[test_guard::test]
    fn leading_plus_sign_is_accepted_for_both_units() {
        assert_celsius("+5C", 5.0);
        assert_celsius("+0.5c", 0.5);
        assert_celsius("+5F", -15.0);
        assert_celsius(" +32f ", 0.0);
    }

    #[test_guard::test]
    fn plus_sign_alone_is_a_bad_number() {
        assert_eq!(parse_temperature("+C"), Err(TemperatureError::BadNumber));
        assert_eq!(parse_temperature("+-5C"), Err(TemperatureError::BadNumber));
    }

    #[test_guard::test]
    fn space_between_number_and_unit_is_a_bad_number() {
        for text in ["21.5 C", "21.5   c", "-40 F", "5 f", " 5 C "] {
            assert_eq!(
                parse_temperature(text),
                Err(TemperatureError::BadNumber),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn empty_and_whitespace_only_text_miss_the_unit() {
        assert_eq!(parse_temperature(""), Err(TemperatureError::MissingUnit));
        assert_eq!(
            parse_temperature("    "),
            Err(TemperatureError::MissingUnit)
        );
    }

    #[test_guard::test]
    fn other_units_and_trailing_text_miss_the_unit() {
        for text in ["21K", "21.5 degrees", "warm", "21C!", "21CF x", "21°", "é"] {
            assert_eq!(
                parse_temperature(text),
                Err(TemperatureError::MissingUnit),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn unit_alone_is_a_bad_number() {
        assert_eq!(parse_temperature("C"), Err(TemperatureError::BadNumber));
        assert_eq!(parse_temperature(" f "), Err(TemperatureError::BadNumber));
    }

    #[test_guard::test]
    fn malformed_numbers_are_bad_numbers() {
        for text in ["1.5.2C", "abcF", "--5C", "20°C", "twentyF", "1,5C"] {
            assert_eq!(
                parse_temperature(text),
                Err(TemperatureError::BadNumber),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn spaces_around_the_text_are_ignored_for_both_units() {
        assert_celsius("   21.5C   ", 21.5);
        assert_celsius("   -40f   ", -40.0);
    }
}
