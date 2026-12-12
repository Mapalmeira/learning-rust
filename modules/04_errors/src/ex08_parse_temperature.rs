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
/// Review of module 1: Fahrenheit converts with `c = (f - 32) * 5 / 9`.
/// `str::strip_suffix` removes a suffix and returns `None` when it is not there.
/// `parse::<f64>()` fails with a `ParseFloatError`; turn it into `BadNumber` with `map_err`.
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
}
