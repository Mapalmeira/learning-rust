/// Exercise 9. Returns `true` when `year` is a leap year in the Gregorian calendar.
///
/// A year is a leap year when it is divisible by 4, except years divisible by 100,
/// which are leap years only when they are also divisible by 400.
/// The rule applies to every `u32`, year 0 included.
pub fn is_leap_year(year: u32) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn leap_year_divisible_by_four() {
        assert!(is_leap_year(2024));
    }

    #[test_guard::test]
    fn common_year_not_divisible_by_four() {
        assert!(!is_leap_year(2023));
    }

    #[test_guard::test]
    fn century_is_not_a_leap_year() {
        assert!(!is_leap_year(1900));
    }

    #[test_guard::test]
    fn century_divisible_by_four_hundred_is_a_leap_year() {
        assert!(is_leap_year(2000));
    }

    #[test_guard::test]
    fn leap_year_table() {
        let cases = [
            (1, false),
            (4, true),
            (96, true),
            (100, false),
            (400, true),
            (1600, true),
            (1700, false),
            (1800, false),
            (2000, true),
            (2100, false),
            (2200, false),
            (2400, true),
            (2023, false),
            (2024, true),
            (2025, false),
            (1996, true),
            (2004, true),
            (2001, false),
            (1999, false),
        ];
        for (year, expected) in cases {
            assert_eq!(is_leap_year(year), expected, "year = {year}");
        }
    }

    #[test_guard::test]
    fn leap_year_zero_is_divisible_by_four_hundred() {
        assert!(is_leap_year(0));
    }

    #[test_guard::test]
    fn leap_year_every_multiple_of_four_hundred() {
        for year in (400..=4000).step_by(400) {
            assert!(is_leap_year(year), "year = {year}");
        }
    }

    #[test_guard::test]
    fn leap_year_every_other_century_is_common() {
        for year in (100..=4000).step_by(100).filter(|y| y % 400 != 0) {
            assert!(!is_leap_year(year), "year = {year}");
        }
    }

    #[test_guard::test]
    fn leap_year_odd_and_two_mod_four_years_are_common() {
        for year in 1..=400 {
            if year % 4 != 0 {
                assert!(!is_leap_year(year), "year = {year}");
            }
        }
    }

    #[test_guard::test]
    fn leap_year_at_the_end_of_the_u32_range() {
        assert!(!is_leap_year(u32::MAX));
        assert!(is_leap_year(4_294_967_292));
    }
}
