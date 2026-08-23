use std::fmt;
use crate::tree::arena::GameTree;
use crate::tree::node::{Node, NodeId, PropertyKey};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SgfParseError {
    UnexpectedEof,
    InvalidCharacter(char, usize),
    EmptyTree,
    InvalidStructure(String),
}

impl fmt::Display for SgfParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof => write!(f, "Unexpected end of SGF file"),
            Self::InvalidCharacter(c, pos) => write!(f, "Invalid character '{c}' at position {pos}"),
            Self::EmptyTree => write!(f, "Empty SGF game tree"),
            Self::InvalidStructure(msg) => write!(f, "Invalid SGF structure: {msg}"),
        }
    }
}

impl std::error::Error for SgfParseError {}

/// Parses an SGF string into a GameTree arena.
pub fn parse_sgf(input: &str) -> Result<GameTree, SgfParseError> {
    let chars: Vec<char> = input.chars().collect();
    let mut pos = 0;

    skip_whitespace(&chars, &mut pos);
    if pos >= chars.len() || chars[pos] != '(' {
        return Err(SgfParseError::InvalidStructure("SGF must start with '('".to_string()));
    }

    let mut tree = GameTree {
        nodes: Vec::new(),
        root: NodeId(0),
        current: NodeId(0),
    };

    let root_id = parse_tree_level(&chars, &mut pos, None, &mut tree)?;
    if tree.nodes.is_empty() {
        return Err(SgfParseError::EmptyTree);
    }
    tree.root = root_id;
    tree.current = root_id;

    Ok(tree)
}

fn skip_whitespace(chars: &[char], pos: &mut usize) {
    while *pos < chars.len() && chars[*pos].is_ascii_whitespace() {
        *pos += 1;
    }
}

/// Recursively parses a GameTree branch: '(' Sequence { GameTree } ')'
fn parse_tree_level(
    chars: &[char],
    pos: &mut usize,
    parent_id: Option<NodeId>,
    tree: &mut GameTree,
) -> Result<NodeId, SgfParseError> {
    skip_whitespace(chars, pos);
    if *pos >= chars.len() || chars[*pos] != '(' {
        return Err(SgfParseError::InvalidStructure("Expected '(' at start of game tree branch".to_string()));
    }
    *pos += 1; // Consume '('

    let mut branch_root_id: Option<NodeId> = None;
    let mut last_node_id: Option<NodeId> = parent_id;

    loop {
        skip_whitespace(chars, pos);
        if *pos >= chars.len() {
            return Err(SgfParseError::UnexpectedEof);
        }

        match chars[*pos] {
            ';' => {
                // New Node in current sequence
                *pos += 1; // Consume ';'
                let new_id = NodeId(tree.nodes.len());
                let mut node = Node::new(new_id, last_node_id);

                // Parse properties for this node
                parse_node_properties(chars, pos, &mut node)?;

                // Link in tree
                tree.nodes.push(node);

                if let Some(prev_id) = last_node_id {
                    let prev_first = tree.nodes[prev_id.0].first_child;
                    if let Some(first_child_id) = prev_first {
                        if first_child_id != new_id {
                            // Find last sibling
                            let mut sib = first_child_id;
                            while let Some(next_s) = tree.nodes[sib.0].next_sibling {
                                sib = next_s;
                            }
                            tree.nodes[sib.0].next_sibling = Some(new_id);
                            tree.nodes[new_id.0].prev_sibling = Some(sib);
                        }
                    } else {
                        tree.nodes[prev_id.0].first_child = Some(new_id);
                    }
                }

                if branch_root_id.is_none() {
                    branch_root_id = Some(new_id);
                }
                last_node_id = Some(new_id);
            }
            '(' => {
                // Child sub-variation
                if let Some(current_parent) = last_node_id {
                    parse_tree_level(chars, pos, Some(current_parent), tree)?;
                } else {
                    return Err(SgfParseError::InvalidStructure("Nested '(' before any node in branch".to_string()));
                }
            }
            ')' => {
                *pos += 1; // Consume ')'
                break;
            }
            c => {
                return Err(SgfParseError::InvalidCharacter(c, *pos));
            }
        }
    }

    branch_root_id.ok_or(SgfParseError::EmptyTree)
}

fn parse_node_properties(chars: &[char], pos: &mut usize, node: &mut Node) -> Result<(), SgfParseError> {
    loop {
        skip_whitespace(chars, pos);
        if *pos >= chars.len() {
            break;
        }

        let c = chars[*pos];
        if c == ';' || c == '(' || c == ')' {
            break; // End of node properties
        }

        if !c.is_ascii_alphanumeric() && c != '_' {
            break;
        }

        // Read Property Identifier (e.g. "B", "W", "SZ", "KM", "AB")
        let start_ident = *pos;
        while *pos < chars.len() && (chars[*pos].is_ascii_alphabetic() || chars[*pos] == '_') {
            *pos += 1;
        }
        let ident_str: String = chars[start_ident..*pos].iter().collect();
        let prop_key = PropertyKey::from_str_key(&ident_str);

        // Read one or more values in brackets: [val1][val2]...
        let mut found_value = false;
        loop {
            skip_whitespace(chars, pos);
            if *pos < chars.len() && chars[*pos] == '[' {
                *pos += 1; // Consume '['
                let mut val = String::new();
                let mut escaped = false;

                while *pos < chars.len() {
                    let ch = chars[*pos];
                    *pos += 1;

                    if escaped {
                        val.push(ch);
                        escaped = false;
                    } else if ch == '\\' {
                        escaped = true;
                    } else if ch == ']' {
                        break;
                    } else {
                        val.push(ch);
                    }
                }

                node.add_property_value(prop_key.clone(), val);
                found_value = true;
            } else {
                break;
            }
        }

        if !found_value {
            return Err(SgfParseError::InvalidStructure(format!(
                "Property '{ident_str}' has no bracketed value at pos {}",
                *pos
            )));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_sgf() {
        let sgf = "(;SZ[19]KM[6.5]PB[BlackPlayer]PW[WhitePlayer];B[pd];W[dp];B[pp])";
        let tree = parse_sgf(sgf).unwrap();
        assert_eq!(tree.len(), 4);

        let root = tree.root();
        assert_eq!(root.get_property_str(&PropertyKey::SZ), Some("19"));
        assert_eq!(root.get_property_str(&PropertyKey::KM), Some("6.5"));
        assert_eq!(root.get_property_str(&PropertyKey::PB), Some("BlackPlayer"));

        let node1 = tree.get_node(root.first_child.unwrap()).unwrap();
        assert_eq!(node1.get_property_str(&PropertyKey::B), Some("pd"));
    }

    #[test]
    fn test_parse_variations() {
        let sgf = "(;SZ[19];B[pd](;W[dp];B[pp])(;W[dd];B[cp]))";
        let tree = parse_sgf(sgf).unwrap();
        assert_eq!(tree.len(), 6);

        let root = tree.root();
        let b_pd = tree.get_node(root.first_child.unwrap()).unwrap();

        // b_pd has 2 variations
        let var1 = b_pd.first_child.unwrap();
        let var2 = tree.get_node(var1).unwrap().next_sibling.unwrap();

        let n_var1 = tree.get_node(var1).unwrap();
        let n_var2 = tree.get_node(var2).unwrap();

        assert_eq!(n_var1.get_property_str(&PropertyKey::W), Some("dp"));
        assert_eq!(n_var2.get_property_str(&PropertyKey::W), Some("dd"));
    }
}
