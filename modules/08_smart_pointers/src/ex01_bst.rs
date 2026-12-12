#[derive(Debug)]
struct Node {
    value: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

/// A binary search tree of distinct integers.
///
/// Smaller values go to the left of a node and larger values to the right.
/// A node cannot contain itself directly, because its size would be infinite.
/// `Box` stores the child on the heap and gives the node a fixed size.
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
    ///
    /// Hint: write a recursive helper that takes `&mut Option<Box<Node>>`,
    /// the slot where a node lives or where a new node can be placed.
    pub fn insert(&mut self, value: i32) -> bool {
        todo!()
    }

    /// Exercise 1b. Returns `true` when `value` is in the tree.
    pub fn contains(&self, value: i32) -> bool {
        todo!()
    }

    /// Exercise 1c. Returns all values in ascending order.
    ///
    /// Visit the left subtree, then the node, then the right subtree.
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
        assert!(Bst::new().insert(5));
    }

    #[test]
    fn insert_reports_a_duplicate() {
        let mut tree = tree_with(&[5]);
        assert!(!tree.insert(5));
    }

    #[test]
    fn contains_finds_inserted_values() {
        let tree = tree_with(&[5, 3, 8]);
        assert!(tree.contains(3) && tree.contains(8));
    }

    #[test]
    fn contains_rejects_missing_values() {
        let tree = tree_with(&[5, 3, 8]);
        assert!(!tree.contains(4));
    }

    #[test]
    fn empty_tree_contains_nothing() {
        assert!(!Bst::new().contains(1));
    }

    #[test]
    fn in_order_is_sorted() {
        let tree = tree_with(&[5, 3, 8, 1, 4, 9]);
        assert_eq!(tree.in_order(), vec![1, 3, 4, 5, 8, 9]);
    }

    #[test]
    fn in_order_skips_duplicates() {
        let tree = tree_with(&[2, 1, 2, 1]);
        assert_eq!(tree.in_order(), vec![1, 2]);
    }

    #[test]
    fn in_order_of_empty_tree() {
        assert_eq!(Bst::new().in_order(), Vec::<i32>::new());
    }
}
