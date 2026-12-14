#[derive(Debug)]
struct Node {
    value: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

/// A binary search tree of distinct integers.
///
/// Smaller values go to the left of a node and larger values to the right.
#[derive(Debug, Default)]
pub struct Bst {
    root: Option<Box<Node>>,
}

impl Bst {
    /// Creates an empty tree.
    pub fn new() -> Self {
        Bst { root: None }
    }

    /// Exercise 1a. Adds `value` to the tree and returns `true`.
    /// Returns `false` and leaves the tree unchanged when `value` is already present.
    pub fn insert(&mut self, value: i32) -> bool {
        todo!()
    }

    /// Exercise 1b. Returns `true` when `value` is in the tree.
    pub fn contains(&self, value: i32) -> bool {
        todo!()
    }

    /// Exercise 1c. Returns all values in ascending order.
    pub fn in_order(&self) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree_with(values: &[i32]) -> Bst {
        let mut tree = Bst::new();
        for &value in values {
            tree.insert(value);
        }
        tree
    }

    #[test]
    fn insert_reports_a_new_value() {
        test_guard::bounded(|| {
            assert!(Bst::new().insert(5));
        });
    }

    #[test]
    fn insert_reports_a_duplicate() {
        test_guard::bounded(|| {
            let mut tree = tree_with(&[5]);
            assert!(!tree.insert(5));
        });
    }

    #[test]
    fn contains_finds_inserted_values() {
        test_guard::bounded(|| {
            let tree = tree_with(&[5, 3, 8]);
            assert!(tree.contains(3) && tree.contains(8));
        });
    }

    #[test]
    fn contains_rejects_missing_values() {
        test_guard::bounded(|| {
            let tree = tree_with(&[5, 3, 8]);
            assert!(!tree.contains(4));
        });
    }

    #[test]
    fn empty_tree_contains_nothing() {
        test_guard::bounded(|| {
            assert!(!Bst::new().contains(1));
        });
    }

    #[test]
    fn in_order_is_sorted() {
        test_guard::bounded(|| {
            let tree = tree_with(&[5, 3, 8, 1, 4, 9]);
            assert_eq!(tree.in_order(), vec![1, 3, 4, 5, 8, 9]);
        });
    }

    #[test]
    fn in_order_skips_duplicates() {
        test_guard::bounded(|| {
            let tree = tree_with(&[2, 1, 2, 1]);
            assert_eq!(tree.in_order(), vec![1, 2]);
        });
    }

    #[test]
    fn in_order_of_empty_tree() {
        test_guard::bounded(|| {
            assert_eq!(Bst::new().in_order(), Vec::<i32>::new());
        });
    }

    #[test]
    fn insert_reports_a_duplicate_without_changing_the_tree() {
        test_guard::bounded(|| {
            let mut tree = tree_with(&[5, 3, 8]);
            assert!(!tree.insert(3));
            assert!(!tree.insert(8));
            assert!(!tree.insert(5));
            assert_eq!(tree.in_order(), vec![3, 5, 8]);
        });
    }

    #[test]
    fn insert_reports_each_new_value_below_and_above_the_root() {
        test_guard::bounded(|| {
            let mut tree = tree_with(&[5]);
            assert!(tree.insert(3));
            assert!(tree.insert(8));
            assert!(tree.insert(4));
            assert!(tree.insert(6));
        });
    }

    #[test]
    fn insert_accepts_a_value_only_once() {
        test_guard::bounded(|| {
            let mut tree = Bst::new();
            assert_eq!(
                (tree.insert(7), tree.insert(7), tree.insert(7)),
                (true, false, false)
            );
        });
    }

    #[test]
    fn single_node_tree() {
        test_guard::bounded(|| {
            let tree = tree_with(&[42]);
            assert_eq!(tree.in_order(), vec![42]);
            assert!(tree.contains(42));
            assert!(!tree.contains(41) && !tree.contains(43));
        });
    }

    #[test]
    fn contains_searches_both_sides_at_every_depth() {
        test_guard::bounded(|| {
            let values = [50, 30, 70, 20, 40, 60, 80, 10, 45, 65, 90];
            let tree = tree_with(&values);
            for value in values {
                assert!(tree.contains(value), "{value} should be found");
            }
        });
    }

    #[test]
    fn contains_rejects_values_outside_the_range_of_the_tree() {
        test_guard::bounded(|| {
            let tree = tree_with(&[50, 30, 70]);
            assert!(!tree.contains(29) && !tree.contains(71));
            assert!(!tree.contains(i32::MIN) && !tree.contains(i32::MAX));
        });
    }

    #[test]
    fn contains_rejects_gaps_between_stored_values() {
        test_guard::bounded(|| {
            let tree = tree_with(&[50, 30, 70, 40, 60]);
            for missing in [31, 39, 41, 49, 51, 59, 61, 69] {
                assert!(!tree.contains(missing), "{missing} is not stored");
            }
        });
    }

    #[test]
    fn in_order_sorts_descending_insertions() {
        test_guard::bounded(|| {
            let tree = tree_with(&[5, 4, 3, 2, 1]);
            assert_eq!(tree.in_order(), vec![1, 2, 3, 4, 5]);
        });
    }

    #[test]
    fn in_order_sorts_ascending_insertions() {
        test_guard::bounded(|| {
            let tree = tree_with(&[1, 2, 3, 4, 5]);
            assert_eq!(tree.in_order(), vec![1, 2, 3, 4, 5]);
        });
    }

    #[test]
    fn in_order_sorts_a_zigzag_tree() {
        test_guard::bounded(|| {
            let tree = tree_with(&[10, 1, 9, 2, 8, 3]);
            assert_eq!(tree.in_order(), vec![1, 2, 3, 8, 9, 10]);
        });
    }

    #[test]
    fn negative_values_are_ordered_below_zero() {
        test_guard::bounded(|| {
            let tree = tree_with(&[0, -5, 5, -10, -1]);
            assert_eq!(tree.in_order(), vec![-10, -5, -1, 0, 5]);
            assert!(tree.contains(-1) && !tree.contains(-2));
        });
    }

    #[test]
    fn i32_extremes_are_stored_in_order() {
        test_guard::bounded(|| {
            let tree = tree_with(&[0, i32::MAX, i32::MIN, i32::MAX - 1, i32::MIN + 1]);
            assert_eq!(
                tree.in_order(),
                vec![i32::MIN, i32::MIN + 1, 0, i32::MAX - 1, i32::MAX]
            );
            assert!(tree.contains(i32::MIN) && tree.contains(i32::MAX));
        });
    }

    #[test]
    fn extremes_alone_do_not_confuse_each_other() {
        test_guard::bounded(|| {
            let tree = tree_with(&[i32::MAX]);
            assert!(!tree.contains(i32::MIN) && !tree.contains(i32::MAX - 1));
            let tree = tree_with(&[i32::MIN]);
            assert!(!tree.contains(i32::MAX) && !tree.contains(i32::MIN + 1));
        });
    }

    #[test]
    fn long_degenerate_tree_keeps_every_value() {
        test_guard::bounded(|| {
            let values: Vec<i32> = (0..1000).collect();
            let mut tree = Bst::new();
            for &value in &values {
                assert!(tree.insert(value));
            }
            assert_eq!(tree.in_order(), values);
            assert!(tree.contains(0) && tree.contains(999) && !tree.contains(1000));
        });
    }

    #[test]
    fn duplicates_in_a_degenerate_tree_are_rejected() {
        test_guard::bounded(|| {
            let mut tree = tree_with(&[1, 2, 3]);
            assert!(!tree.insert(1) && !tree.insert(3));
            assert_eq!(tree.in_order(), vec![1, 2, 3]);
        });
    }
}
