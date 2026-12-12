use std::collections::HashMap;

/// Exercise 11. Counts the whitespace-separated words of `text`, without copying them.
///
/// Review of module 5, exercise 1, with borrowed keys: the map holds `&'a str` slices of `text`
/// instead of owned `String`s, so it cannot outlive `text`. The count is case-sensitive.
pub fn count_words<'a>(text: &'a str) -> HashMap<&'a str, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_counted() {
        let counts = count_words("to be or not to be");
        assert_eq!((counts["to"], counts["be"], counts["or"], counts.len()), (2, 2, 1, 4));
    }

    #[test]
    fn count_is_case_sensitive() {
        assert_eq!(count_words("A a").len(), 2);
    }

    #[test]
    fn keys_point_into_the_text() {
        let text = String::from("word");
        let counts = count_words(&text);
        let key = counts.keys().next().unwrap();
        assert!(std::ptr::eq(*key, text.as_str()));
    }
}
