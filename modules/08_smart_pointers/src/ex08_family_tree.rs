use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// A tree node that knows its children and its parent.
///
/// A child does not keep its parent alive.
#[derive(Debug)]
pub struct TreeNode {
    pub value: i32,
    parent: RefCell<Weak<TreeNode>>,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

impl TreeNode {
    /// Creates a node without parent or children.
    pub fn new(value: i32) -> Rc<TreeNode> {
        Rc::new(TreeNode {
            value,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    /// Exercise 8a. Makes `child` a child of `parent`: it is added to the parent's children and its parent link is set.
    /// `child` has no parent yet, and it is neither `parent` nor one of its ancestors.
    pub fn add_child(parent: &Rc<TreeNode>, child: Rc<TreeNode>) {
        todo!()
    }

    /// Exercise 8b. Returns the parent's value, or `None` for a root or when the parent no longer exists.
    pub fn parent_value(&self) -> Option<i32> {
        todo!()
    }

    /// Exercise 8c. Returns the sum of this node's value and the values of all its descendants.
    /// The sum fits in an `i32`.
    pub fn subtree_sum(&self) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_knows_its_parent() {
        test_guard::bounded(|| {
            let root = TreeNode::new(1);
            let child = TreeNode::new(2);
            TreeNode::add_child(&root, Rc::clone(&child));
            assert_eq!((child.parent_value(), root.parent_value()), (Some(1), None));
        });
    }

    #[test]
    fn subtree_sum_adds_all_descendants() {
        test_guard::bounded(|| {
            let root = TreeNode::new(1);
            let child = TreeNode::new(2);
            TreeNode::add_child(&child, TreeNode::new(3));
            TreeNode::add_child(&root, child);
            TreeNode::add_child(&root, TreeNode::new(4));
            assert_eq!(root.subtree_sum(), 10);
        });
    }

    #[test]
    fn parent_link_does_not_keep_the_parent_alive() {
        test_guard::bounded(|| {
            let child = TreeNode::new(2);
            {
                let root = TreeNode::new(1);
                TreeNode::add_child(&root, Rc::clone(&child));
                assert_eq!(Rc::strong_count(&root), 1);
            }
            assert_eq!(child.parent_value(), None);
        });
    }

    #[test]
    fn new_node_has_no_parent_and_sums_to_its_value() {
        test_guard::bounded(|| {
            let node = TreeNode::new(-7);
            assert_eq!((node.parent_value(), node.subtree_sum()), (None, -7));
        });
    }

    #[test]
    fn parent_value_is_the_direct_parent_not_the_root() {
        test_guard::bounded(|| {
            let root = TreeNode::new(1);
            let middle = TreeNode::new(2);
            let leaf = TreeNode::new(3);
            TreeNode::add_child(&middle, Rc::clone(&leaf));
            TreeNode::add_child(&root, Rc::clone(&middle));
            assert_eq!(
                (leaf.parent_value(), middle.parent_value()),
                (Some(2), Some(1))
            );
        });
    }

    #[test]
    fn every_child_knows_the_parent() {
        test_guard::bounded(|| {
            let root = TreeNode::new(10);
            let a = TreeNode::new(1);
            let b = TreeNode::new(2);
            TreeNode::add_child(&root, Rc::clone(&a));
            TreeNode::add_child(&root, Rc::clone(&b));
            assert_eq!((a.parent_value(), b.parent_value()), (Some(10), Some(10)));
        });
    }

    #[test]
    fn parent_link_works_for_a_parent_with_value_zero_or_negative() {
        test_guard::bounded(|| {
            let zero = TreeNode::new(0);
            let negative = TreeNode::new(-4);
            let child = TreeNode::new(1);
            TreeNode::add_child(&zero, Rc::clone(&child));
            assert_eq!(child.parent_value(), Some(0));
            let other = TreeNode::new(2);
            TreeNode::add_child(&negative, Rc::clone(&other));
            assert_eq!(other.parent_value(), Some(-4));
        });
    }

    #[test]
    fn subtree_sum_of_a_leaf_is_its_own_value() {
        test_guard::bounded(|| {
            let root = TreeNode::new(1);
            let leaf = TreeNode::new(5);
            TreeNode::add_child(&root, Rc::clone(&leaf));
            assert_eq!(leaf.subtree_sum(), 5);
        });
    }

    #[test]
    fn subtree_sum_of_an_inner_node_excludes_ancestors_and_siblings() {
        test_guard::bounded(|| {
            let root = TreeNode::new(100);
            let inner = TreeNode::new(1);
            TreeNode::add_child(&inner, TreeNode::new(2));
            TreeNode::add_child(&inner, TreeNode::new(3));
            TreeNode::add_child(&root, Rc::clone(&inner));
            TreeNode::add_child(&root, TreeNode::new(1000));
            assert_eq!(inner.subtree_sum(), 6);
        });
    }

    #[test]
    fn subtree_sum_counts_a_deep_chain_and_negative_values() {
        test_guard::bounded(|| {
            let root = TreeNode::new(1);
            let mut last = Rc::clone(&root);
            for value in [-2, 3, -4, 5] {
                let next = TreeNode::new(value);
                TreeNode::add_child(&last, Rc::clone(&next));
                last = next;
            }
            assert_eq!(root.subtree_sum(), 3);
        });
    }

    #[test]
    fn subtree_sum_counts_children_added_after_a_first_sum() {
        test_guard::bounded(|| {
            let root = TreeNode::new(1);
            TreeNode::add_child(&root, TreeNode::new(2));
            assert_eq!(root.subtree_sum(), 3);
            TreeNode::add_child(&root, TreeNode::new(4));
            assert_eq!(root.subtree_sum(), 7);
        });
    }

    #[test]
    fn subtree_sum_counts_equal_values_in_different_nodes() {
        test_guard::bounded(|| {
            let root = TreeNode::new(5);
            TreeNode::add_child(&root, TreeNode::new(5));
            TreeNode::add_child(&root, TreeNode::new(5));
            assert_eq!(root.subtree_sum(), 15);
        });
    }

    #[test]
    fn subtree_sum_does_not_depend_on_the_caller_keeping_the_child() {
        test_guard::bounded(|| {
            let root = TreeNode::new(1);
            TreeNode::add_child(&root, TreeNode::new(2));
            assert_eq!(root.subtree_sum(), 3);
        });
    }

    #[test]
    fn parent_holds_a_strong_reference_to_each_child() {
        test_guard::bounded(|| {
            let root = TreeNode::new(1);
            let child = TreeNode::new(2);
            TreeNode::add_child(&root, Rc::clone(&child));
            assert_eq!(Rc::strong_count(&child), 2);
        });
    }

    #[test]
    fn child_holds_only_a_weak_reference_to_the_parent() {
        test_guard::bounded(|| {
            let root = TreeNode::new(1);
            let a = TreeNode::new(2);
            let b = TreeNode::new(3);
            TreeNode::add_child(&root, Rc::clone(&a));
            TreeNode::add_child(&root, Rc::clone(&b));
            assert_eq!((Rc::strong_count(&root), Rc::weak_count(&root)), (1, 2));
        });
    }

    #[test]
    fn children_are_released_with_the_parent() {
        test_guard::bounded(|| {
            let root = TreeNode::new(1);
            let child = TreeNode::new(2);
            TreeNode::add_child(&root, Rc::clone(&child));
            drop(root);
            assert_eq!(Rc::strong_count(&child), 1);
        });
    }

    #[test]
    fn child_outlives_its_dropped_parent_without_a_parent_value() {
        test_guard::bounded(|| {
            let child = TreeNode::new(2);
            let grandchild = TreeNode::new(3);
            TreeNode::add_child(&child, Rc::clone(&grandchild));
            {
                let root = TreeNode::new(1);
                TreeNode::add_child(&root, Rc::clone(&child));
                assert_eq!(child.parent_value(), Some(1));
            }
            assert_eq!(child.parent_value(), None);
            assert_eq!(child.subtree_sum(), 5);
            assert_eq!(grandchild.parent_value(), Some(2));
        });
    }
}
