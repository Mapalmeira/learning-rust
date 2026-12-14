use std::collections::HashMap;

/// Exercise 11. Counts the whitespace-separated words of `text`, without copying them.
///
/// The count is case-sensitive.
pub fn count_words<'a>(text: &'a str) -> HashMap<&'a str, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn words_are_counted() {
        let counts = count_words("to be or not to be");
        assert_eq!(
            (counts["to"], counts["be"], counts["or"], counts.len()),
            (2, 2, 1, 4)
        );
    }

    #[test_guard::test]
    fn count_is_case_sensitive() {
        assert_eq!(count_words("A a").len(), 2);
    }

    #[test_guard::test]
    fn keys_point_into_the_text() {
        let text = String::from("word");
        let counts = count_words(&text);
        let key = counts.keys().next().unwrap();
        assert!(std::ptr::eq(*key, text.as_str()));
    }

    #[test_guard::test]
    fn empty_text_has_no_words() {
        assert!(count_words("").is_empty());
    }

    #[test_guard::test]
    fn whitespace_only_text_has_no_words() {
        assert!(count_words(" \t\n  ").is_empty());
    }

    #[test_guard::test]
    fn a_single_word_is_counted_once() {
        let counts = count_words("solo");
        assert_eq!((counts["solo"], counts.len()), (1, 1));
    }

    #[test_guard::test]
    fn repeated_whitespace_never_makes_an_empty_word() {
        let counts = count_words("  a   a \n\n a\t");
        assert_eq!((counts["a"], counts.len()), (3, 1));
    }

    #[test_guard::test]
    fn words_are_split_on_any_whitespace() {
        let counts = count_words("a\tb\nc d\r\ne");
        assert_eq!(counts.len(), 5);
        assert!(counts.values().all(|&n| n == 1));
    }

    #[test_guard::test]
    fn punctuation_is_part_of_the_word() {
        let counts = count_words("be be, be.");
        assert_eq!(
            (counts["be"], counts["be,"], counts["be."], counts.len()),
            (1, 1, 1, 3)
        );
    }

    #[test_guard::test]
    fn a_word_that_is_a_prefix_of_another_is_counted_apart() {
        let counts = count_words("go gopher go");
        assert_eq!((counts["go"], counts["gopher"]), (2, 1));
    }

    #[test_guard::test]
    fn multibyte_words_are_counted() {
        let counts = count_words("é → é 🦀 → é");
        assert_eq!(
            (counts["é"], counts["→"], counts["🦀"], counts.len()),
            (3, 2, 1, 3)
        );
    }

    #[test_guard::test]
    fn counts_add_up_to_the_number_of_words() {
        let counts = count_words("a b a c b a");
        assert_eq!(counts.values().sum::<usize>(), 6);
    }

    #[test_guard::test]
    fn every_key_is_a_slice_of_the_text() {
        let text = String::from("aa b aa  cc");
        let counts = count_words(&text);
        let start = text.as_ptr() as usize;
        let end = start + text.len();
        for key in counts.keys() {
            let p = key.as_ptr() as usize;
            assert!(
                start <= p && p + key.len() <= end,
                "key {key:?} is not inside the text"
            );
        }
    }
}
