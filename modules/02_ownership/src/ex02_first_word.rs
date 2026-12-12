/// Exercise 2. Returns the part of `text` before the first space, or all of `text` when it has no space.
///
/// The result is a slice of `text`, not a new `String`: no memory is copied.
/// The compiler infers that the returned reference lives as long as `text` (module 7 explains how).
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
