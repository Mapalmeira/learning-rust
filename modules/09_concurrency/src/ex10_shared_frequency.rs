use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread;

/// Exercise 10. Counts the letters of all `texts` in lower case, one thread per text,
/// with every thread updating one shared `BTreeMap<char, usize>`.
///
/// Exercise 4 merged per-thread maps sent over a channel; this time the map is shared behind
/// `Arc<Mutex<...>>`. Count each text into a local map first and lock only once to merge it:
/// locking for every single letter would make the threads wait on each other.
pub fn shared_frequency(texts: Vec<String>) -> BTreeMap<char, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_of_all_texts_are_merged() {
        let counts = shared_frequency(vec!["Ab".to_string(), "a!".to_string()]);
        assert_eq!(counts.into_iter().collect::<Vec<_>>(), vec![('a', 2), ('b', 1)]);
    }

    #[test]
    fn no_texts() {
        assert!(shared_frequency(vec![]).is_empty());
    }
}
