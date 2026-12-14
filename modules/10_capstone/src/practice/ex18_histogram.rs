use std::collections::BTreeMap;
use std::fmt;

/// Counts of labels, printable as a bar chart.
#[derive(Debug, Default)]
pub struct Histogram {
    counts: BTreeMap<String, usize>,
}

impl Histogram {
    /// Exercise 18a. Builds a histogram of the whitespace-separated words of `text`, in lower case.
    pub fn from_words(text: &str) -> Self {
        todo!()
    }
}

/// Exercise 18b. Prints one line per label, alphabetically: the label padded to the width of the longest label,
/// then ` | `, then one `#` per occurrence. Lines are separated by `\n`, with no newline at the end.
///
/// ```text
/// a    | ##
/// bird | #
/// ```
///
/// Labels are measured in characters.
impl fmt::Display for Histogram {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from_words(text: &str) -> Histogram {
        Histogram::from_words(text)
    }

    #[test_guard::test]
    fn bars_are_aligned() {
        let histogram = from_words("bird a A");
        assert_eq!(histogram.to_string(), "a    | ##\nbird | #");
    }

    #[test_guard::test]
    fn padding_counts_characters() {
        let histogram = from_words("pé pé x");
        assert_eq!(histogram.to_string(), "pé | ##\nx  | #");
    }

    #[test_guard::test]
    fn empty_histogram_prints_nothing() {
        assert_eq!(from_words("").to_string(), "");
    }

    #[test_guard::test]
    fn whitespace_only_text_prints_nothing() {
        assert_eq!(from_words(" \t\n ").to_string(), "");
    }

    #[test_guard::test]
    fn one_word_is_one_line_without_newline() {
        assert_eq!(from_words("x").to_string(), "x | #");
    }

    #[test_guard::test]
    fn bars_have_one_mark_per_occurrence() {
        let text = "a ".repeat(12);
        assert_eq!(from_words(&text).to_string(), "a | ############");
    }

    #[test_guard::test]
    fn words_are_split_on_any_whitespace() {
        let histogram = from_words("a\tb\n a   b\r\nc");
        assert_eq!(histogram.to_string(), "a | ##\nb | ##\nc | #");
    }

    #[test_guard::test]
    fn words_are_lower_cased_before_counting() {
        let histogram = from_words("Rust RUST rust");
        assert_eq!(histogram.to_string(), "rust | ###");
    }

    #[test_guard::test]
    fn unicode_words_are_lower_cased_too() {
        let histogram = from_words("ÉCOLE école");
        assert_eq!(histogram.to_string(), "école | ##");
    }

    #[test_guard::test]
    fn punctuation_belongs_to_the_word() {
        let histogram = from_words("a, a");
        assert_eq!(histogram.to_string(), "a  | #\na, | #");
    }

    #[test_guard::test]
    fn lines_are_alphabetical_whatever_the_input_order() {
        let histogram = from_words("pear fig apple fig");
        assert_eq!(histogram.to_string(), "apple | #\nfig   | ##\npear  | #");
    }

    #[test_guard::test]
    fn labels_of_equal_length_get_no_padding() {
        let histogram = from_words("ab cd ab");
        assert_eq!(histogram.to_string(), "ab | ##\ncd | #");
    }

    #[test_guard::test]
    fn the_width_is_that_of_the_longest_label_in_characters() {
        let histogram = from_words("abc éé");
        assert_eq!(histogram.to_string(), "abc | #\néé  | #");
    }

    #[test_guard::test]
    fn wide_characters_count_as_one_each() {
        let histogram = from_words("日本語 a");
        assert_eq!(histogram.to_string(), "a   | #\n日本語 | #");
    }

    #[test_guard::test]
    fn the_longest_label_may_come_first_or_last() {
        let histogram = from_words("aaaa b");
        assert_eq!(histogram.to_string(), "aaaa | #\nb    | #");
        let histogram = from_words("a bbbb");
        assert_eq!(histogram.to_string(), "a    | #\nbbbb | #");
    }
}
