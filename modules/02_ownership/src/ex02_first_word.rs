/// Exercise 2. Returns the part of `text` before the first space, or all of `text` when it has no space.
///
/// The result must be a slice of `text`, not a new `String`.
pub fn first_word(text: &str) -> &str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_word_stops_at_the_first_space() {
        assert_eq!(first_word("hello brave world"), "hello");
    }

    #[test]
    fn first_word_of_a_single_word() {
        assert_eq!(first_word("hello"), "hello");
    }

    #[test]
    fn first_word_of_empty_text() {
        assert_eq!(first_word(""), "");
    }
}
