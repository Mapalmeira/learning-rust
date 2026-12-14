/// Degrees Celsius. A struct with one unnamed field is called a newtype: it gives a plain `f64` a meaning,
/// so the compiler refuses to mix up the two scales.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Celsius(pub f64);

/// Degrees Fahrenheit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fahrenheit(pub f64);

/// Exercise 13a. Converts Celsius to Fahrenheit: `f = c * 9 / 5 + 32`.
impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        todo!()
    }
}

/// Exercise 13b. Converts Fahrenheit to Celsius.
impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Self {
        todo!()
    }
}

/// Exercise 13c. Returns the warmest temperature, in Celsius, of a list given in Fahrenheit, or `None` when it is empty.
pub fn warmest(readings: &[Fahrenheit]) -> Option<Celsius> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    #[test_guard::test]
    fn celsius_to_fahrenheit() {
        assert_close(Fahrenheit::from(Celsius(100.0)).0, 212.0);
    }

    #[test_guard::test]
    fn fahrenheit_to_celsius_with_into() {
        let c: Celsius = Fahrenheit(32.0).into();
        assert_close(c.0, 0.0);
    }

    #[test_guard::test]
    fn warmest_reading() {
        let c = warmest(&[Fahrenheit(50.0), Fahrenheit(212.0), Fahrenheit(-40.0)]).unwrap();
        assert_close(c.0, 100.0);
    }

    #[test_guard::test]
    fn warmest_of_no_readings() {
        assert_eq!(warmest(&[]), None);
    }

    #[test_guard::test]
    fn freezing_and_boiling_points_in_fahrenheit() {
        assert_close(Fahrenheit::from(Celsius(0.0)).0, 32.0);
        assert_close(Fahrenheit::from(Celsius(100.0)).0, 212.0);
    }

    #[test_guard::test]
    fn body_temperature_in_fahrenheit() {
        assert_close(Fahrenheit::from(Celsius(37.0)).0, 98.6);
    }

    #[test_guard::test]
    fn negative_celsius_to_fahrenheit() {
        assert_close(Fahrenheit::from(Celsius(-10.0)).0, 14.0);
        assert_close(Fahrenheit::from(Celsius(-273.15)).0, -459.67);
    }

    #[test_guard::test]
    fn both_scales_meet_at_minus_forty() {
        assert_close(Fahrenheit::from(Celsius(-40.0)).0, -40.0);
        assert_close(Celsius::from(Fahrenheit(-40.0)).0, -40.0);
    }

    #[test_guard::test]
    fn fahrenheit_to_celsius_for_known_values() {
        let cases = [
            (212.0, 100.0),
            (32.0, 0.0),
            (50.0, 10.0),
            (14.0, -10.0),
            (98.6, 37.0),
            (0.0, -160.0 / 9.0),
        ];
        for (f, expected) in cases {
            assert_close(Celsius::from(Fahrenheit(f)).0, expected);
        }
    }

    #[test_guard::test]
    fn conversions_are_inverse_of_each_other() {
        for c in [-100.0, -40.0, -0.5, 0.0, 21.5, 37.0, 100.0] {
            let back = Celsius::from(Fahrenheit::from(Celsius(c)));
            assert_close(back.0, c);
        }
        for f in [-100.0, -40.0, 0.0, 32.0, 98.6, 212.0] {
            let back = Fahrenheit::from(Celsius::from(Fahrenheit(f)));
            assert_close(back.0, f);
        }
    }

    #[test_guard::test]
    fn celsius_converts_with_into() {
        let f: Fahrenheit = Celsius(20.0).into();
        assert_close(f.0, 68.0);
    }

    #[test_guard::test]
    fn warmest_of_a_single_reading_is_converted_to_celsius() {
        let c = warmest(&[Fahrenheit(50.0)]).unwrap();
        assert_close(c.0, 10.0);
    }

    #[test_guard::test]
    fn warmest_is_found_at_the_first_position() {
        let c = warmest(&[Fahrenheit(212.0), Fahrenheit(50.0), Fahrenheit(-40.0)]).unwrap();
        assert_close(c.0, 100.0);
    }

    #[test_guard::test]
    fn warmest_is_found_at_the_last_position() {
        let c = warmest(&[Fahrenheit(-40.0), Fahrenheit(50.0), Fahrenheit(212.0)]).unwrap();
        assert_close(c.0, 100.0);
    }

    #[test_guard::test]
    fn warmest_of_only_negative_readings() {
        let c = warmest(&[Fahrenheit(-40.0), Fahrenheit(-4.0), Fahrenheit(-58.0)]).unwrap();
        assert_close(c.0, -20.0);
    }

    #[test_guard::test]
    fn warmest_of_equal_readings() {
        let c = warmest(&[Fahrenheit(68.0), Fahrenheit(68.0)]).unwrap();
        assert_close(c.0, 20.0);
    }

    #[test_guard::test]
    fn warmest_compares_readings_below_the_freezing_point_of_the_other_scale() {
        let c = warmest(&[Fahrenheit(10.0), Fahrenheit(20.0), Fahrenheit(15.0)]).unwrap();
        assert_close(c.0, (20.0 - 32.0) * 5.0 / 9.0);
    }
}
