use std::collections::HashMap;
use std::sync::mpsc;
use std::thread;

/// Exercise 4. Counts the words of several texts at once, ignoring case.
/// A word is a maximal run of non-whitespace characters.
///
/// Start one thread per text. Each thread counts its own text and sends its `HashMap` through a channel.
/// The main thread merges all received maps into one total.
pub fn parallel_word_count(texts: Vec<String>) -> HashMap<String, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `f` on a helper thread and fails after a few seconds instead of hanging forever.
    fn within_timeout<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = std::sync::mpsc::channel();
        let handle = thread::spawn(move || {
            let _ = tx.send(f());
        });
        match rx.recv_timeout(std::time::Duration::from_secs(5)) {
            Ok(value) => value,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                panic!("the call did not finish within 5 seconds (is a sender never dropped?)")
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => match handle.join() {
                Err(payload) => std::panic::resume_unwind(payload),
                Ok(()) => unreachable!(),
            },
        }
    }

    #[test_guard::test]
    fn word_count_merges_all_texts() {
        let texts = vec!["a b a".to_string(), "B c".to_string(), "a".to_string()];
        let counts = within_timeout(move || parallel_word_count(texts));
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

    #[test_guard::test]
    fn word_count_of_no_text() {
        assert!(within_timeout(|| parallel_word_count(vec![])).is_empty());
    }

    fn count(texts: &[&str]) -> Vec<(String, usize)> {
        let texts: Vec<String> = texts.iter().map(|t| t.to_string()).collect();
        let mut entries: Vec<_> = within_timeout(move || parallel_word_count(texts))
            .into_iter()
            .collect();
        entries.sort();
        entries
    }

    fn entries(items: &[(&str, usize)]) -> Vec<(String, usize)> {
        items.iter().map(|(w, n)| (w.to_string(), *n)).collect()
    }

    #[test_guard::test]
    fn word_count_of_one_text() {
        assert_eq!(count(&["x y x"]), entries(&[("x", 2), ("y", 1)]));
    }

    #[test_guard::test]
    fn word_count_ignores_case_within_a_text() {
        assert_eq!(count(&["Go go GO gO"]), entries(&[("go", 4)]));
    }

    #[test_guard::test]
    fn word_count_splits_on_any_whitespace_and_repeated_separators() {
        assert_eq!(
            count(&["  a\tb\n\nc   a  "]),
            entries(&[("a", 2), ("b", 1), ("c", 1)])
        );
    }

    #[test_guard::test]
    fn word_count_of_blank_texts_is_empty() {
        assert!(count(&["", "   ", "\n\t"]).is_empty());
    }

    #[test_guard::test]
    fn word_count_ignores_case_of_non_ascii_words() {
        assert_eq!(count(&["École école", "ÉCOLE"]), entries(&[("école", 3)]));
    }

    #[test_guard::test]
    fn word_count_adds_the_same_word_from_many_texts() {
        let texts = vec!["w w"; 25];
        assert_eq!(count(&texts), entries(&[("w", 50)]));
    }

    #[test_guard::test]
    fn word_count_keeps_words_of_different_texts_apart() {
        assert_eq!(
            count(&["one", "two", "three"]),
            entries(&[("one", 1), ("three", 1), ("two", 1)])
        );
    }

    #[test_guard::test]
    fn word_count_of_a_text_after_blank_ones_is_not_lost() {
        assert_eq!(count(&["", "z", ""]), entries(&[("z", 1)]));
    }
}
