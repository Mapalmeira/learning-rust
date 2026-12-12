use std::collections::BTreeMap;
use std::fmt;

/// Counts of labels, printable as a bar chart.
#[derive(Debug, Default)]
pub struct Histogram {
    counts: BTreeMap<String, usize>,
}

impl Histogram {
    /// Exercise 18a. Builds a histogram of the whitespace-separated words of `text`, in lower case.
    ///
    /// Review of module 5, exercise 1, inside an associated function.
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
/// Review of module 6: `Display` for your own type. `{:<width$}` pads a value on the right to `width` characters,
/// and `"#".repeat(n)` builds the bar. Measure labels in characters.
impl fmt::Display for Histogram {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bars_are_aligned() {
        let histogram = Histogram::from_words("bird a A");
        assert_eq!(histogram.to_string(), "a    | ##\nbird | #");
    }

    #[test]
    fn padding_counts_characters() {
        let histogram = Histogram::from_words("pé pé x");
        assert_eq!(histogram.to_string(), "pé | ##\nx  | #");
    }

    #[test]
    fn empty_histogram_prints_nothing() {
        assert_eq!(Histogram::from_words("").to_string(), "");
    }
}
