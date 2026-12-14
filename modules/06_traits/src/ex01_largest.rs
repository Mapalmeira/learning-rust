/// Exercise 1. Returns the largest element of `items`, or `None` when `items` is empty.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
    struct Version {
        major: u8,
        minor: u8,
    }

    #[test_guard::test]
    fn largest_of_integers() {
        assert_eq!(largest(&[3, 9, 4]), Some(9));
    }

    #[test_guard::test]
    fn largest_of_floats() {
        assert_eq!(largest(&[1.5, -2.0, 0.5]), Some(1.5));
    }

    #[test_guard::test]
    fn largest_of_chars() {
        assert_eq!(largest(&['a', 'z', 'm']), Some('z'));
    }

    #[test_guard::test]
    fn largest_of_empty_slice() {
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test_guard::test]
    fn largest_of_a_single_element() {
        assert_eq!(largest(&[-7]), Some(-7));
    }

    #[test_guard::test]
    fn largest_when_it_is_the_first_element() {
        assert_eq!(largest(&[9, 3, 4]), Some(9));
    }

    #[test_guard::test]
    fn largest_when_it_is_the_last_element() {
        assert_eq!(largest(&[3, 4, 9]), Some(9));
    }

    #[test_guard::test]
    fn largest_of_only_negative_numbers() {
        assert_eq!(largest(&[-8, -3, -5]), Some(-3));
    }

    #[test_guard::test]
    fn largest_of_equal_elements() {
        assert_eq!(largest(&[4, 4, 4]), Some(4));
    }

    #[test_guard::test]
    fn largest_at_the_limits_of_the_type() {
        assert_eq!(largest(&[i64::MIN, 0, i64::MAX, 1]), Some(i64::MAX));
        assert_eq!(largest(&[u8::MIN, u8::MIN]), Some(0));
        assert_eq!(largest(&[i32::MIN]), Some(i32::MIN));
    }

    #[test_guard::test]
    fn largest_of_other_integer_widths() {
        assert_eq!(largest(&[200u8, 255, 3]), Some(255u8));
        assert_eq!(largest(&[1u64 << 40, 5]), Some(1u64 << 40));
    }

    #[test_guard::test]
    fn largest_of_negative_floats() {
        assert_eq!(largest(&[-1.5, -0.25, -3.0]), Some(-0.25));
    }

    #[test_guard::test]
    fn largest_of_string_slices() {
        assert_eq!(largest(&["pear", "zebra", "apple"]), Some("zebra"));
        assert_eq!(largest(&["a", "ab"]), Some("ab"));
    }

    #[test_guard::test]
    fn largest_of_chars_beyond_ascii() {
        assert_eq!(largest(&['z', 'é', 'a']), Some('é'));
    }

    #[test_guard::test]
    fn largest_of_a_user_defined_type() {
        let versions = [
            Version { major: 1, minor: 9 },
            Version { major: 2, minor: 0 },
            Version {
                major: 1,
                minor: 10,
            },
        ];
        assert_eq!(largest(&versions), Some(Version { major: 2, minor: 0 }));
    }

    #[test_guard::test]
    fn largest_does_not_modify_the_slice() {
        let items = [2, 8, 5];
        largest(&items);
        assert_eq!(items, [2, 8, 5]);
    }
}
