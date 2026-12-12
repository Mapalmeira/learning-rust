/// Exercise 5. Returns the first sentence of `text`: everything up to and including the first `.`, `!` or `?`.
///
/// When there is no such mark, the whole text is the sentence. Leading spaces are not part of it.
/// One input reference and one output reference: the elision rules tie them together, no annotation needed.
/// `str::find` accepts a closure or an array of characters as the pattern.
pub fn first_sentence(text: &str) -> &str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sentence_ends_at_the_first_mark() {
        assert_eq!(first_sentence("Hi there. How are you?"), "Hi there.");
    }

    #[test]
    fn question_marks_end_sentences() {
        assert_eq!(first_sentence("  Ready? Go!"), "Ready?");
    }

    #[test]
    fn text_without_mark_is_one_sentence() {
        assert_eq!(first_sentence("no end in sight"), "no end in sight");
    }

    #[test]
    fn sentence_outlives_a_temporary_borrow() {
        let text = String::from("One. Two.");
        let sentence;
        {
            let view: &str = &text;
            sentence = first_sentence(view);
        }
        assert_eq!(sentence, "One.");
    }
}
