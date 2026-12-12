/// Exercise 1. Converts degrees Celsius to degrees Fahrenheit.
///
/// The formula is `f = c * 9 / 5 + 32`, so `100.0` becomes `212.0`.
/// Rust never converts between numeric types implicitly: `9 / 5` on integers is `1`.
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celsius_boiling_point() {
        assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
    }

    #[test]
    fn celsius_freezing_point() {
        assert_eq!(celsius_to_fahrenheit(0.0), 32.0);
    }

    #[test]
    fn celsius_below_zero() {
        assert_eq!(celsius_to_fahrenheit(-40.0), -40.0);
    }
}
