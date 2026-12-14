/// Exercise 7. Counts how many times `target` occurs in `text`. The comparison is case-sensitive.
pub fn count_char(text: &str, target: char) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_char(text: &str, target: char) -> usize {
        let text = text.to_owned();
        test_guard::bounded(move || super::count_char(&text, target))
    }

    #[test]
    fn count_char_finds_every_occurrence() {
        assert_eq!(count_char("banana", 'a'), 3);
    }

    #[test]
    fn count_char_is_case_sensitive() {
        assert_eq!(count_char("Aa", 'a'), 1);
    }

    #[test]
    fn count_char_handles_multibyte_characters() {
        assert_eq!(count_char("ação não", 'ã'), 2);
    }

    #[test]
    fn count_char_of_empty_text() {
        assert_eq!(count_char("", 'x'), 0);
    }

    #[test]
    fn count_char_of_absent_character() {
        assert_eq!(count_char("banana", 'z'), 0);
    }

    #[test]
    fn count_char_counts_adjacent_repeats() {
        assert_eq!(count_char("aaaa", 'a'), 4);
    }

    #[test]
    fn count_char_counts_the_first_and_the_last_character() {
        assert_eq!(count_char("abca", 'a'), 2);
    }

    #[test]
    fn count_char_of_a_text_with_a_single_matching_character() {
        assert_eq!(count_char("x", 'x'), 1);
    }

    #[test]
    fn count_char_counts_spaces() {
        assert_eq!(count_char(" a  b ", ' '), 4);
    }

    #[test]
    fn count_char_distinguishes_accented_from_plain_letters() {
        assert_eq!(count_char("éeé", 'e'), 1);
        assert_eq!(count_char("éeé", 'é'), 2);
    }

    #[test]
    fn count_char_finds_four_byte_characters() {
        assert_eq!(count_char("😀a😀😁", '😀'), 2);
    }

    #[test]
    fn count_char_finds_arrows_and_sharp_s() {
        assert_eq!(count_char("→ß→", '→'), 2);
        assert_eq!(count_char("→ß→", 'ß'), 1);
    }
}
