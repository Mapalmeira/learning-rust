/// Exercise 12. Returns the smallest and the largest of three numbers, as a tuple `(min, max)`.
pub fn min_max(a: i32, b: i32, c: i32) -> (i32, i32) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn min_max_in_any_order() {
        assert_eq!(min_max(3, 1, 2), (1, 3));
        assert_eq!(min_max(1, 2, 3), (1, 3));
        assert_eq!(min_max(3, 2, 1), (1, 3));
    }

    #[test_guard::test]
    fn min_max_with_negatives() {
        assert_eq!(min_max(-5, 0, 5), (-5, 5));
    }

    #[test_guard::test]
    fn min_max_of_equal_numbers() {
        assert_eq!(min_max(4, 4, 4), (4, 4));
    }

    #[test_guard::test]
    fn min_max_all_six_orders_of_distinct_numbers() {
        for (a, b, c) in [
            (1, 2, 3),
            (1, 3, 2),
            (2, 1, 3),
            (2, 3, 1),
            (3, 1, 2),
            (3, 2, 1),
        ] {
            assert_eq!(min_max(a, b, c), (1, 3), "input = ({a}, {b}, {c})");
        }
    }

    #[test_guard::test]
    fn min_max_with_a_repeated_minimum() {
        assert_eq!(min_max(1, 1, 5), (1, 5));
        assert_eq!(min_max(1, 5, 1), (1, 5));
        assert_eq!(min_max(5, 1, 1), (1, 5));
    }

    #[test_guard::test]
    fn min_max_with_a_repeated_maximum() {
        assert_eq!(min_max(5, 5, 1), (1, 5));
        assert_eq!(min_max(5, 1, 5), (1, 5));
        assert_eq!(min_max(1, 5, 5), (1, 5));
    }

    #[test_guard::test]
    fn min_max_with_only_negative_numbers() {
        assert_eq!(min_max(-3, -7, -5), (-7, -3));
    }

    #[test_guard::test]
    fn min_max_at_the_extremes_of_i32() {
        assert_eq!(min_max(0, i32::MAX, i32::MIN), (i32::MIN, i32::MAX));
        assert_eq!(min_max(i32::MAX, i32::MIN, -1), (i32::MIN, i32::MAX));
    }

    #[test_guard::test]
    fn min_max_with_a_zero_between_negative_and_positive() {
        assert_eq!(min_max(0, -1, 1), (-1, 1));
        assert_eq!(min_max(7, 0, 9), (0, 9));
        assert_eq!(min_max(-7, 0, -9), (-9, 0));
    }
}
