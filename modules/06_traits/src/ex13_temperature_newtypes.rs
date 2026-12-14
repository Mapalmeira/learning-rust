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

    #[test]
    fn celsius_to_fahrenheit() {
        assert_eq!(Fahrenheit::from(Celsius(100.0)), Fahrenheit(212.0));
    }

    #[test]
    fn fahrenheit_to_celsius_with_into() {
        let c: Celsius = Fahrenheit(32.0).into();
        assert_eq!(c, Celsius(0.0));
    }

    #[test]
    fn warmest_reading() {
        assert_eq!(
            warmest(&[Fahrenheit(50.0), Fahrenheit(212.0), Fahrenheit(-40.0)]),
            Some(Celsius(100.0))
        );
    }

    #[test]
    fn warmest_of_no_readings() {
        assert_eq!(warmest(&[]), None);
    }
}
