/// Exercise 5. Returns the first sentence of `text`: everything up to and including the first `.`, `!` or `?`.
///
/// Leading whitespace is not part of the sentence. When there is no such mark, the sentence is the rest of the text, and its trailing whitespace stays.
pub fn first_sentence(text: &str) -> &str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn sentence_ends_at_the_first_mark() {
        assert_eq!(first_sentence("Hi there. How are you?"), "Hi there.");
    }

    #[test_guard::test]
    fn question_marks_end_sentences() {
        assert_eq!(first_sentence("  Ready? Go!"), "Ready?");
    }

    #[test_guard::test]
    fn text_without_mark_is_one_sentence() {
        assert_eq!(first_sentence("no end in sight"), "no end in sight");
    }

    #[test_guard::test]
    fn sentence_outlives_a_temporary_borrow() {
        let text = String::from("One. Two.");
        let sentence;
        {
            let view: &str = &text;
            sentence = first_sentence(view);
        }
        assert_eq!(sentence, "One.");
    }

    #[test_guard::test]
    fn exclamation_marks_end_sentences() {
        assert_eq!(first_sentence("Stop! Now."), "Stop!");
    }

    #[test_guard::test]
    fn the_first_mark_wins_over_later_ones() {
        assert_eq!(first_sentence("Really? Yes. Ok!"), "Really?");
        assert_eq!(first_sentence("Ok! Yes. Really?"), "Ok!");
        assert_eq!(first_sentence("Yes. Ok! Really?"), "Yes.");
    }

    #[test_guard::test]
    fn repeated_marks_end_at_the_first_one() {
        assert_eq!(first_sentence("Wow!! Next."), "Wow!");
    }

    #[test_guard::test]
    fn a_text_that_is_only_a_mark() {
        assert_eq!(first_sentence("?"), "?");
        assert_eq!(first_sentence("  . rest"), ".");
    }

    #[test_guard::test]
    fn empty_text_has_an_empty_sentence() {
        assert_eq!(first_sentence(""), "");
    }

    #[test_guard::test]
    fn whitespace_only_text_has_an_empty_sentence() {
        assert_eq!(first_sentence("    "), "");
    }

    #[test_guard::test]
    fn a_mark_at_the_very_end_is_included() {
        assert_eq!(first_sentence("The end."), "The end.");
    }

    #[test_guard::test]
    fn text_without_mark_keeps_trailing_spaces() {
        assert_eq!(first_sentence("  open  "), "open  ");
    }

    #[test_guard::test]
    fn all_leading_spaces_are_dropped() {
        assert_eq!(first_sentence("      Hello."), "Hello.");
    }

    #[test_guard::test]
    fn multibyte_text_before_the_mark() {
        assert_eq!(first_sentence("Ça → là é 🦀? Oui."), "Ça → là é 🦀?");
        assert_eq!(first_sentence("  🦀 sans fin"), "🦀 sans fin");
    }

    #[test_guard::test]
    fn sentence_is_a_slice_of_the_text() {
        let text = String::from("   Hi. There.");
        let sentence = first_sentence(&text);
        assert_eq!(sentence.as_ptr() as usize, text.as_ptr() as usize + 3);
        assert_eq!(sentence.len(), 3);
    }

    #[test_guard::test]
    fn leading_tabs_and_newlines_are_not_part_of_the_sentence() {
        assert_eq!(first_sentence("\t\n Hello. World."), "Hello.");
        assert_eq!(first_sentence("\n\nGo!"), "Go!");
    }

    #[test_guard::test]
    fn leading_whitespace_is_dropped_when_there_is_no_mark() {
        assert_eq!(first_sentence("\t open end "), "open end ");
    }

    #[test_guard::test]
    fn a_text_of_only_tabs_and_newlines_has_an_empty_sentence() {
        assert_eq!(first_sentence("\t\n\t"), "");
    }

    #[test_guard::test]
    fn leading_unicode_whitespace_is_not_part_of_the_sentence() {
        assert_eq!(first_sentence("\u{a0}Hi. Bye."), "Hi.");
    }

    #[test_guard::test]
    fn whitespace_inside_the_sentence_is_kept() {
        assert_eq!(first_sentence("a\tb\nc. d"), "a\tb\nc.");
    }
}
