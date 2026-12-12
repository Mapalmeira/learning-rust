/// A temperature in one of two scales. Each variant holds the number of degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Temperature {
    Celsius(f64),
    Fahrenheit(f64),
}

impl Temperature {
    /// Exercise 13a. Returns the temperature in degrees Celsius.
    ///
    /// Review of module 1, exercise 1, backwards: `c = (f - 32) * 5 / 9`.
    pub fn to_celsius(&self) -> f64 {
        todo!()
    }

    /// Exercise 13b. Returns `true` when water freezes at this temperature (0 °C or below).
    pub fn is_freezing(&self) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celsius_stays_celsius() {
        assert_eq!(Temperature::Celsius(21.5).to_celsius(), 21.5);
    }

    #[test]
    fn fahrenheit_is_converted() {
        assert_eq!(Temperature::Fahrenheit(212.0).to_celsius(), 100.0);
    }

    #[test]
    fn freezing_point_in_both_scales() {
        assert!(Temperature::Celsius(0.0).is_freezing() && Temperature::Fahrenheit(32.0).is_freezing());
    }

    #[test]
    fn warm_day_is_not_freezing() {
        assert!(!Temperature::Fahrenheit(50.0).is_freezing());
    }
}
