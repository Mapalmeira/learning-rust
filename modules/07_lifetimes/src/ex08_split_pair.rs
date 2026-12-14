/// Exercise 8. Splits `text` at the first `separator` into the part before and the part after it,
/// or returns `None` when `separator` does not occur.
///
/// Do not use `split_once`. The separator may be a multibyte character such as `'→'`.
pub fn split_pair<'a>(text: &'a str, separator: char) -> Option<(&'a str, &'a str)> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn split_at_the_first_separator() {
        assert_eq!(split_pair("a:b:c", ':'), Some(("a", "b:c")));
    }

    #[test_guard::test]
    fn split_with_a_multibyte_separator() {
        assert_eq!(split_pair("left→right", '→'), Some(("left", "right")));
    }

    #[test_guard::test]
    fn split_without_separator() {
        assert_eq!(split_pair("abc", ':'), None);
    }

    #[test_guard::test]
    fn separator_at_the_start_gives_an_empty_first_part() {
        assert_eq!(split_pair(":abc", ':'), Some(("", "abc")));
    }

    #[test_guard::test]
    fn separator_at_the_end_gives_an_empty_second_part() {
        assert_eq!(split_pair("abc:", ':'), Some(("abc", "")));
    }

    #[test_guard::test]
    fn text_that_is_only_the_separator() {
        assert_eq!(split_pair(":", ':'), Some(("", "")));
    }

    #[test_guard::test]
    fn repeated_separators_split_at_the_first_only() {
        assert_eq!(split_pair("a::b", ':'), Some(("a", ":b")));
        assert_eq!(split_pair("::", ':'), Some(("", ":")));
    }

    #[test_guard::test]
    fn empty_text_has_no_separator() {
        assert_eq!(split_pair("", ':'), None);
    }

    #[test_guard::test]
    fn multibyte_separator_at_the_start_and_end() {
        assert_eq!(split_pair("→x", '→'), Some(("", "x")));
        assert_eq!(split_pair("x→", '→'), Some(("x", "")));
        assert_eq!(split_pair("→", '→'), Some(("", "")));
    }

    #[test_guard::test]
    fn multibyte_text_around_an_ascii_separator() {
        assert_eq!(split_pair("é→ü:ñ🦀:z", ':'), Some(("é→ü", "ñ🦀:z")));
    }

    #[test_guard::test]
    fn four_byte_separator() {
        assert_eq!(split_pair("a🦀b🦀c", '🦀'), Some(("a", "b🦀c")));
    }

    #[test_guard::test]
    fn multibyte_separator_repeated() {
        assert_eq!(split_pair("a→→b", '→'), Some(("a", "→b")));
    }

    #[test_guard::test]
    fn a_similar_character_is_not_the_separator() {
        assert_eq!(split_pair("a←b", '→'), None);
        assert_eq!(split_pair("e é", 'è'), None);
    }

    #[test_guard::test]
    fn parts_are_slices_of_the_text() {
        let text = String::from("é→b");
        let (left, right) = split_pair(&text, '→').unwrap();
        let base = text.as_ptr() as usize;
        assert_eq!(left.as_ptr() as usize, base);
        assert_eq!(right.as_ptr() as usize, base + 5);
    }

    #[test_guard::test]
    fn whitespace_is_not_trimmed() {
        assert_eq!(split_pair(" a : b ", ':'), Some((" a ", " b ")));
    }
}
