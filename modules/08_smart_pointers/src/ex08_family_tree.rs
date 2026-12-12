use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// A tree node that knows its children and its parent.
///
/// Children are owned with `Rc`. The link to the parent must not own it, or parent and child would keep
/// each other alive forever (a cycle). `Weak` points to the parent without counting as an owner;
/// `Weak::upgrade` returns `Some(Rc)` while the parent still exists.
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

    /// Exercise 8a. Makes `child` a child of `parent`: push it onto the children and set its parent link.
    ///
    /// `Rc::downgrade(parent)` creates the `Weak` pointer.
    pub fn add_child(parent: &Rc<TreeNode>, child: Rc<TreeNode>) {
        todo!()
    }

    /// Exercise 8b. Returns the parent's value, or `None` for a root or when the parent no longer exists.
    pub fn parent_value(&self) -> Option<i32> {
        todo!()
    }

    /// Exercise 8c. Returns the sum of this node's value and the values of all its descendants.
    pub fn subtree_sum(&self) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_knows_its_parent() {
        let root = TreeNode::new(1);
        let child = TreeNode::new(2);
        TreeNode::add_child(&root, Rc::clone(&child));
        assert_eq!((child.parent_value(), root.parent_value()), (Some(1), None));
    }

    #[test]
    fn subtree_sum_adds_all_descendants() {
        let root = TreeNode::new(1);
        let child = TreeNode::new(2);
        TreeNode::add_child(&child, TreeNode::new(3));
        TreeNode::add_child(&root, child);
        TreeNode::add_child(&root, TreeNode::new(4));
        assert_eq!(root.subtree_sum(), 10);
    }

    #[test]
    fn parent_link_does_not_keep_the_parent_alive() {
        let child = TreeNode::new(2);
        {
            let root = TreeNode::new(1);
            TreeNode::add_child(&root, Rc::clone(&child));
            assert_eq!(Rc::strong_count(&root), 1);
        }
        assert_eq!(child.parent_value(), None);
    }
}
