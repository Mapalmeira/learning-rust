use std::collections::VecDeque;

/// The most recently used keys, most recent first, holding at most `capacity` of them.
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

    #[test_guard::test]
    fn most_recent_first() {
        let mut recent = RecentList::new(3);
        recent.touch("a");
        recent.touch("b");
        assert_eq!(recent.keys(), vec!["b", "a"]);
    }

    #[test_guard::test]
    fn touching_again_moves_to_the_front() {
        let mut recent = RecentList::new(3);
        for key in ["a", "b", "c", "a"] {
            recent.touch(key);
        }
        assert_eq!(recent.keys(), vec!["a", "c", "b"]);
    }

    #[test_guard::test]
    fn oldest_key_is_dropped_past_the_capacity() {
        let mut recent = RecentList::new(2);
        for key in ["a", "b", "c"] {
            recent.touch(key);
        }
        assert_eq!(recent.keys(), vec!["c", "b"]);
    }

    #[test_guard::test]
    fn zero_capacity_keeps_nothing() {
        let mut recent = RecentList::new(0);
        recent.touch("a");
        assert!(recent.keys().is_empty());
    }

    #[test_guard::test]
    fn a_new_list_is_empty() {
        assert!(RecentList::new(3).keys().is_empty());
    }

    #[test_guard::test]
    fn a_list_at_exactly_its_capacity_drops_nothing() {
        let mut recent = RecentList::new(3);
        for key in ["a", "b", "c"] {
            recent.touch(key);
        }
        assert_eq!(recent.keys(), vec!["c", "b", "a"]);
    }

    #[test_guard::test]
    fn capacity_one_keeps_only_the_latest_key() {
        let mut recent = RecentList::new(1);
        recent.touch("a");
        recent.touch("b");
        assert_eq!(recent.keys(), vec!["b"]);
    }

    #[test_guard::test]
    fn capacity_one_touching_the_same_key_keeps_it() {
        let mut recent = RecentList::new(1);
        recent.touch("a");
        recent.touch("a");
        assert_eq!(recent.keys(), vec!["a"]);
    }

    #[test_guard::test]
    fn zero_capacity_stays_empty_after_many_touches() {
        let mut recent = RecentList::new(0);
        for key in ["a", "b", "a"] {
            recent.touch(key);
        }
        assert!(recent.keys().is_empty());
    }

    #[test_guard::test]
    fn touching_the_front_key_changes_nothing() {
        let mut recent = RecentList::new(3);
        for key in ["a", "b", "b"] {
            recent.touch(key);
        }
        assert_eq!(recent.keys(), vec!["b", "a"]);
    }

    #[test_guard::test]
    fn touching_the_last_key_moves_it_to_the_front() {
        let mut recent = RecentList::new(3);
        for key in ["a", "b", "c", "a"] {
            recent.touch(key);
        }
        assert_eq!(recent.keys(), vec!["a", "c", "b"]);
    }

    #[test_guard::test]
    fn touching_a_middle_key_keeps_the_others_in_order() {
        let mut recent = RecentList::new(5);
        for key in ["a", "b", "c", "d", "e", "c"] {
            recent.touch(key);
        }
        assert_eq!(recent.keys(), vec!["c", "e", "d", "b", "a"]);
    }

    #[test_guard::test]
    fn touching_a_known_key_of_a_full_list_drops_nothing() {
        let mut recent = RecentList::new(2);
        for key in ["a", "b", "a"] {
            recent.touch(key);
        }
        assert_eq!(recent.keys(), vec!["a", "b"]);
    }

    #[test_guard::test]
    fn a_key_appears_only_once() {
        let mut recent = RecentList::new(5);
        for key in ["a", "a", "a"] {
            recent.touch(key);
        }
        assert_eq!(recent.keys(), vec!["a"]);
    }

    #[test_guard::test]
    fn a_dropped_key_can_come_back() {
        let mut recent = RecentList::new(2);
        for key in ["a", "b", "c", "a"] {
            recent.touch(key);
        }
        assert_eq!(recent.keys(), vec!["a", "c"]);
    }

    #[test_guard::test]
    fn keys_are_case_sensitive_and_may_be_unicode() {
        let mut recent = RecentList::new(3);
        for key in ["a", "A", "é"] {
            recent.touch(key);
        }
        assert_eq!(recent.keys(), vec!["é", "A", "a"]);
    }

    #[test_guard::test]
    fn many_touches_keep_only_the_latest_capacity_keys() {
        let mut recent = RecentList::new(3);
        for key in ["1", "2", "3", "4", "5", "6", "7"] {
            recent.touch(key);
        }
        assert_eq!(recent.keys(), vec!["7", "6", "5"]);
    }
}
