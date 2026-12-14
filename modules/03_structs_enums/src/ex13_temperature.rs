/// A temperature in one of two scales. Each variant holds the number of degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Temperature {
    Celsius(f64),
    Fahrenheit(f64),
}

impl Temperature {
    /// Exercise 13a. Returns the temperature in degrees Celsius.
    ///
    /// A Fahrenheit temperature converts with `c = (f - 32) * 5 / 9`.
    pub fn to_celsius(&self) -> f64 {
        todo!()
    }

    /// Exercise 13b. Returns `true` when water freezes at this temperature (0 °C or below).
    ///
    /// The temperature is never NaN.
    pub fn is_freezing(&self) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn celsius_stays_celsius() {
        assert_eq!(Temperature::Celsius(21.5).to_celsius(), 21.5);
    }

    #[test_guard::test]
    fn fahrenheit_is_converted() {
        assert_close(Temperature::Fahrenheit(212.0).to_celsius(), 100.0);
    }

    #[test_guard::test]
    fn freezing_point_in_both_scales() {
        assert!(
            Temperature::Celsius(0.0).is_freezing() && Temperature::Fahrenheit(32.0).is_freezing()
        );
    }

    #[test_guard::test]
    fn warm_day_is_not_freezing() {
        assert!(!Temperature::Fahrenheit(50.0).is_freezing());
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    #[test_guard::test]
    fn freezing_point_of_water_in_fahrenheit_is_zero_celsius() {
        assert_close(Temperature::Fahrenheit(32.0).to_celsius(), 0.0);
    }

    #[test_guard::test]
    fn minus_forty_is_the_same_in_both_scales() {
        assert_close(Temperature::Fahrenheit(-40.0).to_celsius(), -40.0);
    }

    #[test_guard::test]
    fn fahrenheit_conversion_of_body_temperature() {
        assert_close(Temperature::Fahrenheit(98.6).to_celsius(), 37.0);
    }

    #[test_guard::test]
    fn fahrenheit_below_freezing_converts_to_a_negative_celsius() {
        assert_close(Temperature::Fahrenheit(0.0).to_celsius(), -160.0 / 9.0);
    }

    #[test_guard::test]
    fn celsius_conversion_keeps_negative_values() {
        assert_eq!(Temperature::Celsius(-12.5).to_celsius(), -12.5);
    }

    #[test_guard::test]
    fn celsius_just_below_zero_is_freezing() {
        assert!(Temperature::Celsius(-0.1).is_freezing());
    }

    #[test_guard::test]
    fn celsius_just_above_zero_is_not_freezing() {
        assert!(!Temperature::Celsius(0.1).is_freezing());
    }

    #[test_guard::test]
    fn fahrenheit_just_below_thirty_two_is_freezing() {
        assert!(Temperature::Fahrenheit(31.9).is_freezing());
    }

    #[test_guard::test]
    fn fahrenheit_just_above_thirty_two_is_not_freezing() {
        assert!(!Temperature::Fahrenheit(32.1).is_freezing());
    }

    #[test_guard::test]
    fn each_scale_is_compared_against_its_own_freezing_point() {
        assert!(Temperature::Fahrenheit(10.0).is_freezing());
        assert!(!Temperature::Celsius(10.0).is_freezing());
        assert!(!Temperature::Fahrenheit(40.0).is_freezing());
    }
}
