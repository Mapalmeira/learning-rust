use std::collections::BTreeMap;

/// Exercise 3. Groups `words` by their number of characters.
///
/// Words of one group keep their original order.
pub fn group_by_length(words: &[&str]) -> BTreeMap<usize, Vec<String>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test_guard::test]
    fn grouping_collects_words_of_equal_length() {
        let groups = group_by_length(&["to", "be", "or", "not"]);
        assert_eq!(groups[&2], vec!["to", "be", "or"]);
    }

    #[test_guard::test]
    fn grouping_orders_keys_ascending() {
        let groups = group_by_length(&["abc", "a", "ab"]);
        assert_eq!(groups.keys().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
    }

    #[test_guard::test]
    fn grouping_counts_characters_not_bytes() {
        let groups = group_by_length(&["añb"]);
        assert!(groups.contains_key(&3));
    }

    #[test_guard::test]
    fn grouping_of_no_words_is_empty() {
        assert!(group_by_length(&[]).is_empty());
    }

    #[test_guard::test]
    fn grouping_a_single_word() {
        let groups = group_by_length(&["rust"]);
        assert_eq!(groups, BTreeMap::from([(4, strings(&["rust"]))]));
    }

    #[test_guard::test]
    fn grouping_keeps_original_order_inside_a_group() {
        let groups = group_by_length(&["zz", "a", "bb", "y", "aa"]);
        assert_eq!(
            groups,
            BTreeMap::from([(1, strings(&["a", "y"])), (2, strings(&["zz", "bb", "aa"]))])
        );
    }

    #[test_guard::test]
    fn grouping_keeps_duplicate_words() {
        let groups = group_by_length(&["go", "go", "c"]);
        assert_eq!(
            groups,
            BTreeMap::from([(1, strings(&["c"])), (2, strings(&["go", "go"]))])
        );
    }

    #[test_guard::test]
    fn grouping_puts_the_empty_word_under_zero() {
        let groups = group_by_length(&["", "a", ""]);
        assert_eq!(
            groups,
            BTreeMap::from([(0, strings(&["", ""])), (1, strings(&["a"]))])
        );
    }

    #[test_guard::test]
    fn grouping_counts_multibyte_characters_as_one() {
        let groups = group_by_length(&["é", "日本", "ab", "😀"]);
        assert_eq!(
            groups,
            BTreeMap::from([(1, strings(&["é", "😀"])), (2, strings(&["日本", "ab"]))])
        );
    }
}
