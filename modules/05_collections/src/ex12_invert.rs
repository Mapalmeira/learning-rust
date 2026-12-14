use std::collections::HashMap;

/// Exercise 12. Swaps the keys and the values of `map`.
///
/// `{"one": 1, "two": 2}` gives `{1: "one", 2: "two"}`. The values of `map` are distinct.
pub fn invert(map: &HashMap<String, u32>) -> HashMap<u32, String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(map: HashMap<u32, String>) -> Vec<(u32, String)> {
        let mut entries: Vec<_> = map.into_iter().collect();
        entries.sort();
        entries
    }

    #[test_guard::test]
    fn keys_and_values_are_swapped() {
        let map = HashMap::from([("one".to_string(), 1), ("two".to_string(), 2)]);
        let inverted = invert(&map);
        assert_eq!(
            (inverted.get(&1), inverted.get(&2), inverted.len()),
            (Some(&"one".to_string()), Some(&"two".to_string()), 2)
        );
    }

    #[test_guard::test]
    fn original_map_is_still_usable() {
        let map = HashMap::from([("a".to_string(), 7)]);
        invert(&map);
        assert_eq!(map["a"], 7);
    }

    #[test_guard::test]
    fn inverting_an_empty_map_gives_an_empty_map() {
        assert!(invert(&HashMap::new()).is_empty());
    }

    #[test_guard::test]
    fn inverting_a_single_entry() {
        let map = HashMap::from([("solo".to_string(), 3)]);
        assert_eq!(sorted(invert(&map)), vec![(3, "solo".to_string())]);
    }

    #[test_guard::test]
    fn every_entry_keeps_its_own_pair() {
        let map = HashMap::from([
            ("a".to_string(), 3),
            ("b".to_string(), 1),
            ("c".to_string(), 2),
        ]);
        assert_eq!(
            sorted(invert(&map)),
            vec![
                (1, "b".to_string()),
                (2, "c".to_string()),
                (3, "a".to_string())
            ]
        );
    }

    #[test_guard::test]
    fn zero_and_the_largest_value_are_valid_keys() {
        let map = HashMap::from([("min".to_string(), 0), ("max".to_string(), u32::MAX)]);
        assert_eq!(
            sorted(invert(&map)),
            vec![(0, "min".to_string()), (u32::MAX, "max".to_string())]
        );
    }

    #[test_guard::test]
    fn inverted_values_keep_their_exact_text() {
        let map = HashMap::from([("Mixed Case é".to_string(), 1), ("".to_string(), 2)]);
        assert_eq!(
            sorted(invert(&map)),
            vec![(1, "Mixed Case é".to_string()), (2, "".to_string())]
        );
    }

    #[test_guard::test]
    fn original_map_keeps_all_its_entries() {
        let map = HashMap::from([("a".to_string(), 1), ("b".to_string(), 2)]);
        invert(&map);
        assert_eq!(
            map,
            HashMap::from([("a".to_string(), 1), ("b".to_string(), 2)])
        );
    }
}
