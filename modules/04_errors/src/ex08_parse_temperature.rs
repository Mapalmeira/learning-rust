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
pub fn parse_temperature(text: &str) -> Result<f64, TemperatureError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celsius_is_returned_as_is() {
        assert_eq!(parse_temperature("21.5C"), Ok(21.5));
    }

    #[test]
    fn fahrenheit_is_converted() {
        assert_eq!(parse_temperature(" 212f "), Ok(100.0));
    }

    #[test]
    fn negative_temperatures_are_accepted() {
        assert_eq!(parse_temperature("-40F"), Ok(-40.0));
    }

    #[test]
    fn missing_unit_is_an_error() {
        assert_eq!(parse_temperature("21"), Err(TemperatureError::MissingUnit));
    }

    #[test]
    fn bad_number_is_an_error() {
        assert_eq!(parse_temperature("warmC"), Err(TemperatureError::BadNumber));
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn celsius_zero_and_negative_values() {
        assert_eq!(parse_temperature("0C"), Ok(0.0));
        assert_eq!(parse_temperature("-0.5C"), Ok(-0.5));
        assert_eq!(parse_temperature("-273.15C"), Ok(-273.15));
    }

    #[test]
    fn unit_letter_may_be_lower_case() {
        assert_eq!(parse_temperature("21.5c"), Ok(21.5));
        assert_eq!(parse_temperature("32f"), Ok(0.0));
    }

    #[test]
    fn freezing_and_boiling_point_in_fahrenheit() {
        assert_eq!(parse_temperature("32F"), Ok(0.0));
        assert_eq!(parse_temperature("212F"), Ok(100.0));
    }

    #[test]
    fn fahrenheit_below_and_above_freezing() {
        let cases = [("0F", -17.777777777777779), ("98.6F", 37.0), ("-459.67F", -273.15), ("50F", 10.0)];
        for (text, expected) in cases {
            let got = parse_temperature(text).unwrap();
            assert!(close(got, expected), "{text}: got {got}, expected {expected}");
        }
    }

    #[test]
    fn fahrenheit_uses_the_scale_factor_five_ninths() {
        let got = parse_temperature("100F").unwrap();
        assert!(close(got, 37.77777777777778), "got {got}");
    }

    #[test]
    fn empty_and_whitespace_only_text_miss_the_unit() {
        assert_eq!(parse_temperature(""), Err(TemperatureError::MissingUnit));
        assert_eq!(parse_temperature("    "), Err(TemperatureError::MissingUnit));
    }

    #[test]
    fn other_units_and_trailing_text_miss_the_unit() {
        for text in ["21K", "21.5 degrees", "warm", "21C!", "21CF x", "21°", "é"] {
            assert_eq!(parse_temperature(text), Err(TemperatureError::MissingUnit), "input {text:?}");
        }
    }

    #[test]
    fn unit_alone_is_a_bad_number() {
        assert_eq!(parse_temperature("C"), Err(TemperatureError::BadNumber));
        assert_eq!(parse_temperature(" f "), Err(TemperatureError::BadNumber));
    }

    #[test]
    fn malformed_numbers_are_bad_numbers() {
        for text in ["1.5.2C", "abcF", "--5C", "20°C", "twentyF", "1,5C"] {
            assert_eq!(parse_temperature(text), Err(TemperatureError::BadNumber), "input {text:?}");
        }
    }

    #[test]
    fn spaces_around_the_text_are_ignored_for_both_units() {
        assert_eq!(parse_temperature("   21.5C   "), Ok(21.5));
        assert_eq!(parse_temperature("   -40f   "), Ok(-40.0));
    }
}
