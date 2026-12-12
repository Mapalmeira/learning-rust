use std::collections::VecDeque;

/// The most recently used keys, most recent first, holding at most `capacity` of them.
///
/// A `VecDeque` is a vector that grows and shrinks cheaply at both ends.
#[derive(Debug)]
pub struct RecentList {
    capacity: usize,
    keys: VecDeque<String>,
}

impl RecentList {
    /// Exercise 9a. Creates an empty list that keeps at most `capacity` keys.
    pub fn new(capacity: usize) -> Self {
        todo!()
    }

    /// Exercise 9b. Marks `key` as used now: it moves to the front, and appears only once.
    /// When the list grows past its capacity, the least recently used key at the back is dropped.
    ///
    /// Review of module 5: `iter().position` finds an existing key, and `remove`, `push_front`
    /// and `pop_back` do the rest.
    pub fn touch(&mut self, key: &str) {
        todo!()
    }

    /// Exercise 9c. Returns the keys, most recent first, borrowed from the list.
    pub fn keys(&self) -> Vec<&str> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_recent_first() {
        let mut recent = RecentList::new(3);
        recent.touch("a");
        recent.touch("b");
        assert_eq!(recent.keys(), vec!["b", "a"]);
    }

    #[test]
    fn touching_again_moves_to_the_front() {
        let mut recent = RecentList::new(3);
        for key in ["a", "b", "c", "a"] {
            recent.touch(key);
        }
        assert_eq!(recent.keys(), vec!["a", "c", "b"]);
    }

    #[test]
    fn oldest_key_is_dropped_past_the_capacity() {
        let mut recent = RecentList::new(2);
        for key in ["a", "b", "c"] {
            recent.touch(key);
        }
        assert_eq!(recent.keys(), vec!["c", "b"]);
    }

    #[test]
    fn zero_capacity_keeps_nothing() {
        let mut recent = RecentList::new(0);
        recent.touch("a");
        assert!(recent.keys().is_empty());
    }
}
