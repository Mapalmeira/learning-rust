/// Exercise 1. Converts degrees Celsius to degrees Fahrenheit.
///
/// The formula is `f = c * 9 / 5 + 32`, so `100.0` becomes `212.0`.
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn celsius_boiling_point() {
        assert_close(celsius_to_fahrenheit(100.0), 212.0);
    }

    #[test_guard::test]
    fn celsius_freezing_point() {
        assert_close(celsius_to_fahrenheit(0.0), 32.0);
    }

    #[test_guard::test]
    fn celsius_below_zero() {
        assert_close(celsius_to_fahrenheit(-40.0), -40.0);
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "got {actual}, expected {expected}"
        );
    }

    #[test_guard::test]
    fn celsius_fractional_input_keeps_the_fraction() {
        assert_close(celsius_to_fahrenheit(0.5), 32.9);
        assert_close(celsius_to_fahrenheit(37.0), 98.6);
    }

    #[test_guard::test]
    fn celsius_one_degree_is_not_rounded_to_whole_fahrenheit() {
        assert_close(celsius_to_fahrenheit(1.0), 33.8);
    }

    #[test_guard::test]
    fn celsius_absolute_zero() {
        assert_close(celsius_to_fahrenheit(-273.15), -459.67);
    }

    #[test_guard::test]
    fn celsius_negative_below_minus_forty_stays_below() {
        assert_close(celsius_to_fahrenheit(-100.0), -148.0);
    }
}
