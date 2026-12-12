use std::collections::BTreeMap;

/// Exercise 3. Groups `words` by their number of characters.
///
/// Words of one group keep their original order. A `BTreeMap` keeps its keys sorted,
/// which makes the output deterministic.
pub fn group_by_length(words: &[&str]) -> BTreeMap<usize, Vec<String>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouping_collects_words_of_equal_length() {
        let groups = group_by_length(&["to", "be", "or", "not"]);
        assert_eq!(groups[&2], vec!["to", "be", "or"]);
    }

    #[test]
    fn grouping_orders_keys_ascending() {
        let groups = group_by_length(&["abc", "a", "ab"]);
        assert_eq!(groups.keys().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
    }

    #[test]
    fn grouping_counts_characters_not_bytes() {
        let groups = group_by_length(&["añb"]);
        assert!(groups.contains_key(&3));
    }
}
