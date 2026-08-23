use crate::tree::arena::GameTree;
use crate::tree::node::{NodeId, PropertyValue};

/// Serializes a GameTree into a valid SGF FF[4] formatted string.
pub fn serialize_sgf(tree: &GameTree) -> String {
    let mut out = String::new();
    out.push('(');
    serialize_node_and_descendants(tree, tree.root, &mut out);
    out.push(')');
    out
}

fn serialize_node_and_descendants(tree: &GameTree, node_id: NodeId, out: &mut String) {
    let node = match tree.get_node(node_id) {
        Some(n) => n,
        None => return,
    };

    // Serialize current node
    out.push(';');
    for (key, val) in &node.properties {
        out.push_str(key.as_str());
        match val {
            PropertyValue::Single(s) => {
                out.push('[');
                escape_sgf_value(s, out);
                out.push(']');
            }
            PropertyValue::List(list) => {
                for s in list {
                    out.push('[');
                    escape_sgf_value(s, out);
                    out.push(']');
                }
            }
        }
    }

    // Children handling
    let first_child = node.first_child;
    if let Some(child1) = first_child {
        let second_child = tree.get_node(child1).and_then(|c| c.next_sibling);
        if second_child.is_none() {
            // Single child - continue in the same sequence without parentheses
            serialize_node_and_descendants(tree, child1, out);
        } else {
            // Multiple children (variations) - wrap each in parentheses
            let mut curr = Some(child1);
            while let Some(cid) = curr {
                out.push('(');
                serialize_node_and_descendants(tree, cid, out);
                out.push(')');
                curr = tree.get_node(cid).and_then(|c| c.next_sibling);
            }
        }
    }
}

fn escape_sgf_value(val: &str, out: &mut String) {
    for ch in val.chars() {
        match ch {
            ']' => {
                out.push('\\');
                out.push(']');
            }
            '\\' => {
                out.push('\\');
                out.push('\\');
            }
            c => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sgf::parser::parse_sgf;
    use crate::tree::node::PropertyKey;

    #[test]
    fn test_sgf_roundtrip() {
        let sgf = "(;SZ[19]KM[6.50];B[pd](;W[dp];B[pp])(;W[dd];B[cp]))";
        let tree = parse_sgf(sgf).unwrap();
        let serialized = serialize_sgf(&tree);
        let tree2 = parse_sgf(&serialized).unwrap();
        assert_eq!(tree.len(), tree2.len());
    }

    #[test]
    fn test_escape_handling() {
        let mut tree = GameTree::new();
        tree.root_mut().set_property(
            PropertyKey::C,
            PropertyValue::Single("Comment with [brackets] and \\slashes\\.".to_string()),
        );
        let serialized = serialize_sgf(&tree);
        let tree2 = parse_sgf(&serialized).unwrap();
        assert_eq!(
            tree2.root().get_property_str(&PropertyKey::C),
            Some("Comment with [brackets] and \\slashes\\.")
        );
    }
}
