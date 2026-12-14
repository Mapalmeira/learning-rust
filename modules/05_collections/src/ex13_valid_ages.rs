/// Exercise 13. Parses every text of `inputs` as an age from 0 to 150 and keeps only the valid ones, in order.
///
/// Invalid texts are skipped, not reported. Any whitespace around a number is ignored.
/// A leading `+` and leading zeros are accepted (`"+5"` and `"007"` are valid ages).
pub fn valid_ages(inputs: &[&str]) -> Vec<u8> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn invalid_ages_are_skipped() {
        assert_eq!(
            valid_ages(&["42", "abc", " 7 ", "-1", "151", "150"]),
            vec![42, 7, 150]
        );
    }

    #[test_guard::test]
    fn no_valid_ages() {
        assert_eq!(valid_ages(&["x", "1000"]), Vec::<u8>::new());
    }

    #[test_guard::test]
    fn no_inputs_gives_no_ages() {
        assert_eq!(valid_ages(&[]), Vec::<u8>::new());
    }

    #[test_guard::test]
    fn zero_is_a_valid_age() {
        assert_eq!(valid_ages(&["0"]), vec![0]);
    }

    #[test_guard::test]
    fn the_upper_bound_is_included_and_the_next_number_is_not() {
        assert_eq!(valid_ages(&["150", "151"]), vec![150]);
    }

    #[test_guard::test]
    fn numbers_above_the_u8_range_are_skipped() {
        assert_eq!(
            valid_ages(&["255", "256", "300", "65536", "99999999999"]),
            Vec::<u8>::new()
        );
    }

    #[test_guard::test]
    fn negative_numbers_are_skipped() {
        assert_eq!(valid_ages(&["-1", "-150", "5"]), vec![5]);
    }

    #[test_guard::test]
    fn empty_and_blank_texts_are_skipped() {
        assert_eq!(valid_ages(&["", "   ", "3"]), vec![3]);
    }

    #[test_guard::test]
    fn texts_with_extra_characters_are_skipped() {
        assert_eq!(valid_ages(&["4 2", "1.5", "12a", "1,0", "7"]), vec![7]);
    }

    #[test_guard::test]
    fn spaces_on_either_side_are_ignored() {
        assert_eq!(valid_ages(&["  12", "13  ", "   14   "]), vec![12, 13, 14]);
    }

    #[test_guard::test]
    fn valid_ages_keep_their_order_and_duplicates() {
        assert_eq!(
            valid_ages(&["30", "10", "30", "x", "20"]),
            vec![30, 10, 30, 20]
        );
    }

    #[test_guard::test]
    fn the_first_and_the_last_input_are_considered() {
        assert_eq!(valid_ages(&["1", "bad", "2"]), vec![1, 2]);
    }

    #[test_guard::test]
    fn a_leading_plus_sign_is_accepted() {
        assert_eq!(valid_ages(&["+5", "+0", "+150", "+151"]), vec![5, 0, 150]);
    }

    #[test_guard::test]
    fn leading_zeros_are_accepted() {
        assert_eq!(valid_ages(&["007", "000", "0150", "0151"]), vec![7, 0, 150]);
    }

    #[test_guard::test]
    fn a_plus_sign_alone_or_doubled_is_invalid() {
        assert_eq!(valid_ages(&["+", "++5", "+-5", "5+"]), Vec::<u8>::new());
    }

    #[test_guard::test]
    fn tabs_and_newlines_around_a_number_are_ignored() {
        assert_eq!(
            valid_ages(&["\t30", "40\n", "\n 50 \t", "\r\n60"]),
            vec![30, 40, 50, 60]
        );
    }

    #[test_guard::test]
    fn whitespace_inside_a_number_is_invalid() {
        assert_eq!(valid_ages(&["4\t2", "4\n2"]), Vec::<u8>::new());
    }

    #[test_guard::test]
    fn whitespace_only_texts_of_any_kind_are_skipped() {
        assert_eq!(valid_ages(&["\t", "\n", " \t\n "]), Vec::<u8>::new());
    }
}
