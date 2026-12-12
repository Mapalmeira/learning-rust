use std::collections::HashMap;
use std::sync::mpsc;
use std::thread;

/// Exercise 4. Counts the words of several texts at once, ignoring case.
///
/// Start one thread per text. Each thread counts its own text and sends its `HashMap` through a channel.
/// The main thread merges all received maps into one total.
pub fn parallel_word_count(texts: Vec<String>) -> HashMap<String, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_count_merges_all_texts() {
        let texts = vec!["a b a".to_string(), "B c".to_string(), "a".to_string()];
        let counts = parallel_word_count(texts);
        let mut entries: Vec<_> = counts.into_iter().collect();
        entries.sort();
        assert_eq!(
            entries,
            vec![
                ("a".to_string(), 3),
                ("b".to_string(), 2),
                ("c".to_string(), 1)
            ]
        );
    }

    #[test]
    fn word_count_of_no_text() {
        assert!(parallel_word_count(vec![]).is_empty());
    }
}
