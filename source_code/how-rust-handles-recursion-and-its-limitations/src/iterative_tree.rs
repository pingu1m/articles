/// A minimal binary-search-tree node.
pub struct Node {
    pub value: i32,
    pub left: Option<Box<Node>>,
    pub right: Option<Box<Node>>,
}

impl Node {
    pub fn leaf(value: i32) -> Self {
        Node { value, left: None, right: None }
    }

    pub fn new(value: i32, left: Option<Box<Node>>, right: Option<Box<Node>>) -> Self {
        Node { value, left, right }
    }
}

/// Recursive in-order traversal — clean but each tree level adds a frame.
pub fn inorder_recursive(root: &Option<Box<Node>>) -> Vec<i32> {
    let mut result = Vec::new();
    fn walk(node: &Option<Box<Node>>, out: &mut Vec<i32>) {
        if let Some(n) = node {
            walk(&n.left, out);
            out.push(n.value);
            walk(&n.right, out);
        }
    }
    walk(root, &mut result);
    result
}

/// Iterative in-order traversal using an explicit `Vec`-based stack.
/// No recursion — the depth lives on the heap instead of the call stack.
pub fn inorder_iterative(root: &Option<Box<Node>>) -> Vec<i32> {
    let mut result = Vec::new();
    let mut stack: Vec<&Node> = Vec::new();
    let mut current = root.as_deref();

    loop {
        while let Some(node) = current {
            stack.push(node);
            current = node.left.as_deref();
        }
        match stack.pop() {
            Some(node) => {
                result.push(node.value);
                current = node.right.as_deref();
            }
            None => break,
        }
    }

    result
}

/// Helper: build a balanced BST from a sorted slice.
pub fn build_bst(sorted: &[i32]) -> Option<Box<Node>> {
    if sorted.is_empty() {
        return None;
    }
    let mid = sorted.len() / 2;
    Some(Box::new(Node::new(
        sorted[mid],
        build_bst(&sorted[..mid]),
        build_bst(&sorted[mid + 1..]),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_tree() {
        let tree: Option<Box<Node>> = None;
        assert_eq!(inorder_iterative(&tree), Vec::<i32>::new());
        assert_eq!(inorder_recursive(&tree), Vec::<i32>::new());
    }

    #[test]
    fn single_node() {
        let tree = Some(Box::new(Node::leaf(42)));
        assert_eq!(inorder_iterative(&tree), vec![42]);
    }

    #[test]
    fn balanced_bst_returns_sorted() {
        let values = vec![1, 2, 3, 4, 5, 6, 7];
        let tree = build_bst(&values);
        assert_eq!(inorder_iterative(&tree), values);
        assert_eq!(inorder_recursive(&tree), values);
    }

    #[test]
    fn iterative_matches_recursive() {
        let values: Vec<i32> = (1..=100).collect();
        let tree = build_bst(&values);
        assert_eq!(inorder_iterative(&tree), inorder_recursive(&tree));
    }
}
