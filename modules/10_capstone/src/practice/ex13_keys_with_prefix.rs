use std::collections::BTreeMap;

/// Exercise 13. Returns the keys of `map` that start with `prefix`, in order, borrowed from the map.
///
/// The keys must stay valid after `prefix` is gone. As a challenge, avoid scanning every key of the map.
pub fn keys_with_prefix<'a>(map: &'a BTreeMap<String, String>, prefix: &str) -> Vec<&'a str> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> BTreeMap<String, String> {
        ["user:2", "config", "user:1", "username", "zebra"]
            .into_iter()
            .map(|k| (k.to_string(), String::new()))
            .collect()
    }

    #[test_guard::test]
    fn keys_are_selected_in_order() {
        assert_eq!(
            keys_with_prefix(&sample(), "user"),
            vec!["user:1", "user:2", "username"]
        );
    }

    #[test_guard::test]
    fn empty_prefix_selects_everything() {
        assert_eq!(keys_with_prefix(&sample(), "").len(), 5);
    }

    #[test_guard::test]
    fn keys_outlive_the_prefix() {
        let map = sample();
        let keys = {
            let prefix = String::from("user:");
            keys_with_prefix(&map, &prefix)
        };
        assert_eq!(keys, vec!["user:1", "user:2"]);
    }

    #[test_guard::test]
    fn no_key_matches() {
        assert!(keys_with_prefix(&sample(), "nope").is_empty());
    }

    fn map_of(keys: &[&str]) -> BTreeMap<String, String> {
        keys.iter()
            .map(|k| (k.to_string(), String::new()))
            .collect()
    }

    #[test_guard::test]
    fn empty_prefix_selects_everything_in_order() {
        assert_eq!(
            keys_with_prefix(&sample(), ""),
            vec!["config", "user:1", "user:2", "username", "zebra"]
        );
    }

    #[test_guard::test]
    fn empty_map_has_no_keys() {
        assert!(keys_with_prefix(&BTreeMap::new(), "a").is_empty());
        assert!(keys_with_prefix(&BTreeMap::new(), "").is_empty());
    }

    #[test_guard::test]
    fn a_key_equal_to_the_prefix_is_selected() {
        let map = map_of(&["user", "users", "use"]);
        assert_eq!(keys_with_prefix(&map, "user"), vec!["user", "users"]);
    }

    #[test_guard::test]
    fn a_key_shorter_than_the_prefix_is_not_selected() {
        let map = map_of(&["us", "user"]);
        assert_eq!(keys_with_prefix(&map, "user"), vec!["user"]);
    }

    #[test_guard::test]
    fn the_prefix_must_be_at_the_start_of_the_key() {
        let map = map_of(&["my-user", "user", "xuser"]);
        assert_eq!(keys_with_prefix(&map, "user"), vec!["user"]);
    }

    #[test_guard::test]
    fn matching_is_case_sensitive() {
        let map = map_of(&["User", "user", "USER"]);
        assert_eq!(keys_with_prefix(&map, "user"), vec!["user"]);
    }

    #[test_guard::test]
    fn neighbours_in_the_order_are_not_selected() {
        let map = map_of(&["usea", "user", "user\u{0}", "userz", "uses", "usf"]);
        assert_eq!(
            keys_with_prefix(&map, "user"),
            vec!["user", "user\u{0}", "userz"]
        );
    }

    #[test_guard::test]
    fn prefixes_may_be_unicode() {
        let map = map_of(&["e", "é", "é1", "éa", "ü"]);
        assert_eq!(keys_with_prefix(&map, "é"), vec!["é", "é1", "éa"]);
    }

    #[test_guard::test]
    fn keys_with_the_largest_character_after_the_prefix_are_selected() {
        let map = map_of(&["a", "a\u{10FFFF}", "a\u{10FFFF}b", "b"]);
        assert_eq!(
            keys_with_prefix(&map, "a"),
            vec!["a", "a\u{10FFFF}", "a\u{10FFFF}b"]
        );
    }

    #[test_guard::test]
    fn a_prefix_longer_than_every_key_selects_nothing() {
        assert!(keys_with_prefix(&sample(), "username-long").is_empty());
    }

    #[test_guard::test]
    fn a_prefix_before_every_key_selects_nothing() {
        assert!(keys_with_prefix(&sample(), "A").is_empty());
    }
}
