/// Exercise 7. Counts how many times `target` occurs in `text`. The comparison is case-sensitive.
///
/// Review of exercise 1: the function only reads the text, so it borrows a `&str`.
/// Iterate with `text.chars()`; a `char` compares with `==`.
pub fn count_char(text: &str, target: char) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
