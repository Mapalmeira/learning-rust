use std::collections::BTreeMap;

/// Exercise 13. Returns the keys of `map` that start with `prefix`, in order, borrowed from the map.
///
/// Review of module 7: the result borrows from `map` (lifetime `'a`) but not from `prefix`.
/// Review of module 5: a `BTreeMap` iterates in key order. For a challenge, use `map.range(prefix.to_string()..)`
/// and stop at the first key without the prefix, instead of scanning every key.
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

    #[test]
    fn keys_are_selected_in_order() {
        assert_eq!(keys_with_prefix(&sample(), "user"), vec!["user:1", "user:2", "username"]);
    }

    #[test]
    fn empty_prefix_selects_everything() {
        assert_eq!(keys_with_prefix(&sample(), "").len(), 5);
    }

    #[test]
    fn keys_outlive_the_prefix() {
        let map = sample();
        let keys = {
            let prefix = String::from("user:");
            keys_with_prefix(&map, &prefix)
        };
        assert_eq!(keys, vec!["user:1", "user:2"]);
    }

    #[test]
    fn no_key_matches() {
        assert!(keys_with_prefix(&sample(), "nope").is_empty());
    }
}
