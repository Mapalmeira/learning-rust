use std::collections::HashMap;

/// Exercise 12. Swaps the keys and the values of `map`.
///
/// `{"one": 1, "two": 2}` gives `{1: "one", 2: "two"}`. The values of `map` are distinct.
/// Iterating over `&HashMap` yields `(&K, &V)` pairs; `clone` the strings, because `map` is only borrowed.
pub fn invert(map: &HashMap<String, u32>) -> HashMap<u32, String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_values_are_swapped() {
        let map = HashMap::from([("one".to_string(), 1), ("two".to_string(), 2)]);
        let inverted = invert(&map);
        assert_eq!(
            (inverted.get(&1), inverted.get(&2), inverted.len()),
            (Some(&"one".to_string()), Some(&"two".to_string()), 2)
        );
    }

    #[test]
    fn original_map_is_still_usable() {
        let map = HashMap::from([("a".to_string(), 7)]);
        invert(&map);
        assert_eq!(map["a"], 7);
    }
}
