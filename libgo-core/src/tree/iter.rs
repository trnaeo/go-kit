use crate::tree::arena::GameTree;
use crate::tree::node::{Node, NodeId};

/// Iterator over the main line from a given starting node.
pub struct MainLineIter<'a> {
    tree: &'a GameTree,
    current: Option<NodeId>,
}

impl<'a> MainLineIter<'a> {
    pub fn new(tree: &'a GameTree, start: NodeId) -> Self {
        Self {
            tree,
            current: Some(start),
        }
    }
}

impl<'a> Iterator for MainLineIter<'a> {
    type Item = &'a Node;

    fn next(&mut self) -> Option<Self::Item> {
        let curr_id = self.current?;
        let node = self.tree.get_node(curr_id)?;
        self.current = node.first_child;
        Some(node)
    }
}

/// Iterator over all direct children (variations) of a node.
pub struct ChildrenIter<'a> {
    tree: &'a GameTree,
    current: Option<NodeId>,
}

impl<'a> ChildrenIter<'a> {
    pub fn new(tree: &'a GameTree, parent_id: NodeId) -> Self {
        let first_child = tree.get_node(parent_id).and_then(|n| n.first_child);
        Self {
            tree,
            current: first_child,
        }
    }
}

impl<'a> Iterator for ChildrenIter<'a> {
    type Item = &'a Node;

    fn next(&mut self) -> Option<Self::Item> {
        let curr_id = self.current?;
        let node = self.tree.get_node(curr_id)?;
        self.current = node.next_sibling;
        Some(node)
    }
}

/// Iterator yielding the path of node IDs from root down to the target node.
pub struct PathIter<'a> {
    tree: &'a GameTree,
    path: Vec<NodeId>,
    index: usize,
}

impl<'a> PathIter<'a> {
    pub fn new(tree: &'a GameTree, target: NodeId) -> Self {
        let mut path = Vec::new();
        let mut curr = Some(target);
        while let Some(id) = curr {
            path.push(id);
            curr = tree.get_node(id).and_then(|n| n.parent);
        }
        path.reverse();
        Self {
            tree,
            path,
            index: 0,
        }
    }
}

impl<'a> Iterator for PathIter<'a> {
    type Item = &'a Node;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.path.len() {
            let id = self.path[self.index];
            self.index += 1;
            self.tree.get_node(id)
        } else {
            None
        }
    }
}
