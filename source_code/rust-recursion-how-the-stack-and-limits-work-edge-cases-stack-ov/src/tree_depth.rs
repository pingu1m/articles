/// A minimal binary tree node.
pub struct TreeNode {
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

impl TreeNode {
    pub fn leaf() -> Self {
        TreeNode { left: None, right: None }
    }

    /// Build a left-skewed tree of the given depth (useful for stress tests).
    pub fn left_skewed(depth: usize) -> Option<Box<TreeNode>> {
        let mut root = Box::new(TreeNode::leaf());
        let mut current = &mut root;
        for _ in 1..depth {
            current.left = Some(Box::new(TreeNode::leaf()));
            current = current.left.as_mut().unwrap();
        }
        Some(root)
    }
}

/// Recursive max-depth calculation.
/// Depth of an empty tree is 0; a single node is 1.
pub fn max_depth_recursive(node: &Option<Box<TreeNode>>) -> usize {
    match node {
        None => 0,
        Some(n) => {
            let left = max_depth_recursive(&n.left);
            let right = max_depth_recursive(&n.right);
            1 + left.max(right)
        }
    }
}

/// Iterative max-depth using an explicit stack — safe for arbitrarily deep trees.
pub fn max_depth_iterative(root: &Option<Box<TreeNode>>) -> usize {
    let root = match root {
        Some(r) => r,
        None => return 0,
    };

    let mut max = 0usize;
    // Each entry is (node_ref, current_depth).
    let mut stack: Vec<(&TreeNode, usize)> = vec![(root, 1)];

    while let Some((node, depth)) = stack.pop() {
        max = max.max(depth);
        if let Some(ref left) = node.left {
            stack.push((left, depth + 1));
        }
        if let Some(ref right) = node.right {
            stack.push((right, depth + 1));
        }
    }
    max
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_tree() {
        let tree: Option<Box<TreeNode>> = None;
        assert_eq!(max_depth_recursive(&tree), 0);
        assert_eq!(max_depth_iterative(&tree), 0);
    }

    #[test]
    fn single_node() {
        let tree = Some(Box::new(TreeNode::leaf()));
        assert_eq!(max_depth_recursive(&tree), 1);
        assert_eq!(max_depth_iterative(&tree), 1);
    }

    #[test]
    fn balanced_tree_depth_3() {
        let tree = Some(Box::new(TreeNode {
            left: Some(Box::new(TreeNode {
                left: Some(Box::new(TreeNode::leaf())),
                right: Some(Box::new(TreeNode::leaf())),
            })),
            right: Some(Box::new(TreeNode {
                left: None,
                right: Some(Box::new(TreeNode::leaf())),
            })),
        }));
        assert_eq!(max_depth_recursive(&tree), 3);
        assert_eq!(max_depth_iterative(&tree), 3);
    }

    #[test]
    fn left_skewed_depth_100() {
        let tree = TreeNode::left_skewed(100);
        assert_eq!(max_depth_recursive(&tree), 100);
        assert_eq!(max_depth_iterative(&tree), 100);
    }

    #[test]
    fn left_skewed_deep_iterative_only() {
        // 10 000 deep — the iterative version handles this easily.
        // The recursive version would likely survive on most platforms but
        // we only assert the iterative version to keep the test safe.
        let tree = TreeNode::left_skewed(10_000);
        assert_eq!(max_depth_iterative(&tree), 10_000);
    }
}
