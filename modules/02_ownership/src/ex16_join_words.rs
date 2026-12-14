/// Exercise 16. Joins `words` into one `String`, putting `separator` between neighbours.
///
/// `join_words(&["a", "b", "c"], "-")` is `"a-b-c"`; no word gives `""`.
pub fn join_words(words: &[&str], separator: &str) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn join_with_a_dash() {
        assert_eq!(join_words(&["a", "b", "c"], "-"), "a-b-c");
    }

    #[test_guard::test]
    fn join_with_a_longer_separator() {
        assert_eq!(join_words(&["x", "y"], ", "), "x, y");
    }

    #[test_guard::test]
    fn join_of_one_word() {
        assert_eq!(join_words(&["solo"], "-"), "solo");
    }

    #[test_guard::test]
    fn join_of_no_words() {
        assert_eq!(join_words(&[], "-"), "");
    }

    #[test_guard::test]
    fn join_of_no_words_with_an_empty_separator() {
        assert_eq!(join_words(&[], ""), "");
    }

    #[test_guard::test]
    fn join_with_an_empty_separator() {
        assert_eq!(join_words(&["a", "b", "c"], ""), "abc");
    }

    #[test_guard::test]
    fn join_of_one_word_does_not_add_a_separator() {
        assert_eq!(join_words(&["solo"], ", "), "solo");
    }

    #[test_guard::test]
    fn join_of_one_empty_word_is_empty() {
        assert_eq!(join_words(&[""], "-"), "");
    }

    #[test_guard::test]
    fn join_of_two_empty_words_is_one_separator() {
        assert_eq!(join_words(&["", ""], "-"), "-");
    }

    #[test_guard::test]
    fn join_keeps_an_empty_first_word() {
        assert_eq!(join_words(&["", "a"], "-"), "-a");
    }

    #[test_guard::test]
    fn join_keeps_an_empty_last_word() {
        assert_eq!(join_words(&["a", ""], "-"), "a-");
    }

    #[test_guard::test]
    fn join_keeps_an_empty_word_in_the_middle() {
        assert_eq!(join_words(&["a", "", "b"], "-"), "a--b");
    }

    #[test_guard::test]
    fn join_with_a_separator_longer_than_the_words() {
        assert_eq!(
            join_words(&["a", "b", "c"], " and then "),
            "a and then b and then c"
        );
    }

    #[test_guard::test]
    fn join_with_multibyte_words_and_separator() {
        assert_eq!(join_words(&["é", "ß", "😀"], " → "), "é → ß → 😀");
    }

    #[test_guard::test]
    fn join_keeps_spaces_inside_words() {
        assert_eq!(join_words(&[" a ", "b "], "|"), " a |b ");
    }
}
