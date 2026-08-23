use crate::color::{Color, Move};
use crate::tree::iter::{ChildrenIter, MainLineIter, PathIter};
use crate::tree::node::{Node, NodeId, PropertyKey, PropertyValue};

/// Flat arena storing all GameTree nodes contiguously in a single `Vec<Node>`.
#[derive(Debug, Clone, PartialEq)]
pub struct GameTree {
    pub nodes: Vec<Node>,
    pub root: NodeId,
    pub current: NodeId,
}

impl GameTree {
    pub fn new() -> Self {
        let root_node = Node::new(NodeId(0), None);
        Self {
            nodes: vec![root_node],
            root: NodeId(0),
            current: NodeId(0),
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    #[inline]
    pub fn current(&self) -> &Node {
        &self.nodes[self.current.0]
    }

    #[inline]
    pub fn current_mut(&mut self) -> &mut Node {
        &mut self.nodes[self.current.0]
    }

    #[inline]
    pub fn root(&self) -> &Node {
        &self.nodes[self.root.0]
    }

    #[inline]
    pub fn root_mut(&mut self) -> &mut Node {
        &mut self.nodes[self.root.0]
    }

    #[inline]
    pub fn get_node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id.0)
    }

    #[inline]
    pub fn get_node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.nodes.get_mut(id.0)
    }

    pub fn set_current(&mut self, id: NodeId) -> bool {
        if id.0 < self.nodes.len() {
            self.current = id;
            true
        } else {
            false
        }
    }

    /// Adds a new child node to `parent_id` and links it in the tree.
    pub fn add_child(&mut self, parent_id: NodeId) -> NodeId {
        let new_id = NodeId(self.nodes.len());
        let new_node = Node::new(new_id, Some(parent_id));
        self.nodes.push(new_node);

        let parent_first_child = self.nodes[parent_id.0].first_child;
        if let Some(first_child_id) = parent_first_child {
            // Find the last sibling in the list
            let mut last_id = first_child_id;
            while let Some(next_id) = self.nodes[last_id.0].next_sibling {
                last_id = next_id;
            }
            self.nodes[last_id.0].next_sibling = Some(new_id);
            self.nodes[new_id.0].prev_sibling = Some(last_id);
        } else {
            self.nodes[parent_id.0].first_child = Some(new_id);
        }

        new_id
    }

    /// Adds a move at the current position.
    /// If an existing child has the same move, navigates to it without duplicating.
    /// Otherwise creates a new child node, sets the property, and moves `current` to it.
    pub fn play_move(&mut self, color: Color, mv: Move, board_size: usize) -> NodeId {
        let curr_id = self.current;
        let mv_sgf = mv.to_sgf();

        // Check existing children
        let mut child_id = self.nodes[curr_id.0].first_child;
        while let Some(cid) = child_id {
            if self.nodes[cid.0].move_played(board_size) == Some((color, mv)) {
                self.current = cid;
                return cid;
            }
            child_id = self.nodes[cid.0].next_sibling;
        }

        // Create new child
        let new_id = self.add_child(curr_id);
        let key = match color {
            Color::Black => PropertyKey::B,
            Color::White => PropertyKey::W,
        };
        self.nodes[new_id.0].set_property(key, PropertyValue::Single(mv_sgf));
        self.current = new_id;
        new_id
    }

    /// Promotes `node_id` to be the primary branch (first child) of its parent.
    pub fn promote_variation(&mut self, node_id: NodeId) {
        let parent_id = match self.nodes[node_id.0].parent {
            Some(p) => p,
            None => return, // Root cannot be promoted
        };

        if self.nodes[parent_id.0].first_child == Some(node_id) {
            return; // Already primary
        }

        // Unlink node_id from sibling list
        let prev = self.nodes[node_id.0].prev_sibling;
        let next = self.nodes[node_id.0].next_sibling;

        if let Some(p) = prev {
            self.nodes[p.0].next_sibling = next;
        }
        if let Some(n) = next {
            self.nodes[n.0].prev_sibling = prev;
        }

        // Link as first child
        let old_first = self.nodes[parent_id.0].first_child;
        self.nodes[node_id.0].prev_sibling = None;
        self.nodes[node_id.0].next_sibling = old_first;
        if let Some(of) = old_first {
            self.nodes[of.0].prev_sibling = Some(node_id);
        }
        self.nodes[parent_id.0].first_child = Some(node_id);
    }

    /// Navigates one step forward along the primary branch (first child).
    pub fn step_forward(&mut self) -> Option<NodeId> {
        if let Some(child) = self.nodes[self.current.0].first_child {
            self.current = child;
            Some(child)
        } else {
            None
        }
    }

    /// Navigates one step backward to parent.
    pub fn step_backward(&mut self) -> Option<NodeId> {
        if let Some(parent) = self.nodes[self.current.0].parent {
            self.current = parent;
            Some(parent)
        } else {
            None
        }
    }

    /// Navigates to next variation (sibling).
    pub fn step_to_next_variation(&mut self) -> Option<NodeId> {
        if let Some(sibling) = self.nodes[self.current.0].next_sibling {
            self.current = sibling;
            Some(sibling)
        } else {
            None
        }
    }

    /// Navigates to previous variation (sibling).
    pub fn step_to_prev_variation(&mut self) -> Option<NodeId> {
        if let Some(sibling) = self.nodes[self.current.0].prev_sibling {
            self.current = sibling;
            Some(sibling)
        } else {
            None
        }
    }

    pub fn mainline(&self) -> MainLineIter<'_> {
        MainLineIter::new(self, self.root)
    }

    pub fn children(&self, parent_id: NodeId) -> ChildrenIter<'_> {
        ChildrenIter::new(self, parent_id)
    }

    pub fn path_to(&self, target: NodeId) -> PathIter<'_> {
        PathIter::new(self, target)
    }

    /// Parses an SGF string directly into a `GameTree`.
    pub fn from_sgf(sgf_str: &str) -> Result<Self, crate::sgf::parser::SgfParseError> {
        crate::sgf::parser::parse_sgf(sgf_str)
    }

    /// Serializes this `GameTree` into an SGF FF[4] formatted string.
    pub fn to_sgf(&self) -> String {
        crate::sgf::serializer::serialize_sgf(self)
    }
}

impl Default for GameTree {
    fn default() -> Self {
        Self::new()
    }
}

impl std::str::FromStr for GameTree {
    type Err = crate::sgf::parser::SgfParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_sgf(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coord::Point;

    #[test]
    fn test_tree_construction_and_variations() {
        let mut tree = GameTree::new();
        let n1 = tree.play_move(Color::Black, Move::Place(Point::new(3, 3)), 19);
        let n2 = tree.play_move(Color::White, Move::Place(Point::new(15, 15)), 19);

        assert_eq!(tree.len(), 3);
        assert_eq!(tree.current, n2);

        // Go back to n1 and create a variation
        tree.set_current(n1);
        let n2_var = tree.play_move(Color::White, Move::Place(Point::new(15, 3)), 19);

        assert_eq!(tree.len(), 4);
        assert_eq!(tree.nodes[n1.0].first_child, Some(n2));
        assert_eq!(tree.nodes[n2.0].next_sibling, Some(n2_var));

        // Promote variation
        tree.promote_variation(n2_var);
        assert_eq!(tree.nodes[n1.0].first_child, Some(n2_var));
        assert_eq!(tree.nodes[n2_var.0].next_sibling, Some(n2));
    }

    #[test]
    fn test_tree_sgf_methods() {
        let sgf = "(;SZ[19]KM[6.5];B[pd];W[dp])";
        let tree = GameTree::from_sgf(sgf).unwrap();
        assert_eq!(tree.len(), 3);

        let serialized = tree.to_sgf();
        let tree2: GameTree = serialized.parse().unwrap();
        assert_eq!(tree.len(), tree2.len());
    }
}
