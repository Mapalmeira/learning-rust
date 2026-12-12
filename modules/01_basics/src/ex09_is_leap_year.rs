/// Exercise 9. Returns `true` when `year` is a leap year in the Gregorian calendar.
///
/// A year is a leap year when it is divisible by 4, except years divisible by 100,
/// which are leap years only when they are also divisible by 400.
/// Practice: boolean operators `&&`, `||` and `!`. The whole body can be one expression.
pub fn is_leap_year(year: u32) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_year_divisible_by_four() {
        assert!(is_leap_year(2024));
    }

    #[test]
    fn common_year_not_divisible_by_four() {
        assert!(!is_leap_year(2023));
    }

    #[test]
    fn century_is_not_a_leap_year() {
        assert!(!is_leap_year(1900));
    }

    #[test]
    fn century_divisible_by_four_hundred_is_a_leap_year() {
        assert!(is_leap_year(2000));
    }
}
