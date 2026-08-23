use std::collections::HashMap;

use iced::alignment::{Horizontal, Vertical};
use iced::mouse::{self, Button, Cursor};
use iced::widget::canvas::{self, Action, Canvas, Frame, Geometry, Path, Program, Stroke, Text};
use iced::widget::{container, scrollable};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Theme};
use libgo_core::tree::{GameTree, NodeId, PropertyKey};

use crate::messages::Message;
use crate::styles::{ACCENT_BLUE, ACCENT_GOLD, BG_CARD, BORDER_COLOR};

const NODE_RADIUS: f32 = 11.0;
const X_SPACING: f32 = 34.0;
const Y_SPACING: f32 = 30.0;
const PADDING: f32 = 20.0;

/// State for the interactive 2D Visual GameTree canvas widget.
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct TreeWidgetState {
    pub offset_y: f32,
    pub drag_start_y: Option<f32>,
    pub hovered_node: Option<NodeId>,
}

/// Canvas Program for rendering the GameTree AST.
pub struct TreeProgram<'a> {
    tree: &'a GameTree,
    offset_y: f32,
}

impl<'a> TreeProgram<'a> {
    pub fn new(tree: &'a GameTree, offset_y: f32) -> Self {
        Self { tree, offset_y }
    }
}

struct NodeLayout {
    pos: Point,
    is_mainline: bool,
    has_comment: bool,
    has_analysis: bool,
    is_black: Option<bool>,
    move_number: Option<usize>,
}

impl<'a> Program<Message, Theme, Renderer> for TreeProgram<'a> {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: Cursor,
    ) -> Option<Action<Message>> {
        let cursor_pos = match cursor.position_in(bounds) {
            Some(p) => p,
            None => return None,
        };

        let layout_map = compute_tree_layout(self.tree, self.offset_y);

        match event {
            iced::Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => {
                for (id, layout) in &layout_map {
                    let dx = cursor_pos.x - layout.pos.x;
                    let dy = cursor_pos.y - layout.pos.y;
                    if dx * dx + dy * dy <= (NODE_RADIUS + 4.0) * (NODE_RADIUS + 4.0) {
                        return Some(Action::publish(Message::SelectTreeNode(*id)));
                    }
                }
            }
            _ => {}
        }

        None
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let layout_map = compute_tree_layout(self.tree, self.offset_y);

        // 1. Draw Branch Edges (lines between parents and children)
        for (id, node) in self.tree.nodes.iter().enumerate() {
            let node_id = NodeId(id);
            if let Some(parent_id) = node.parent {
                if let (Some(child_layout), Some(parent_layout)) =
                    (layout_map.get(&node_id), layout_map.get(&parent_id))
                {
                    let is_main = child_layout.is_mainline && parent_layout.is_mainline;
                    let line_stroke = Stroke {
                        style: canvas::Style::Solid(if is_main {
                            Color::from_rgb(0.70, 0.75, 0.85)
                        } else {
                            Color::from_rgba(0.45, 0.50, 0.60, 0.6)
                        }),
                        width: if is_main { 2.5 } else { 1.5 },
                        ..Default::default()
                    };

                    let line_path = Path::line(parent_layout.pos, child_layout.pos);
                    frame.stroke(&line_path, line_stroke);
                }
            }
        }

        // 2. Draw Nodes
        let current_id = self.tree.current;
        for (id, layout) in &layout_map {
            let is_current = *id == current_id;

            // Highlight ring for active node
            if is_current {
                let ring_path = Path::circle(layout.pos, NODE_RADIUS + 4.0);
                frame.stroke(
                    &ring_path,
                    Stroke {
                        style: canvas::Style::Solid(ACCENT_GOLD),
                        width: 2.5,
                        ..Default::default()
                    },
                );
            }

            // Node Circle
            let circle_path = Path::circle(layout.pos, NODE_RADIUS);
            let (fill_color, border_color) = match layout.is_black {
                Some(true) => (Color::from_rgb(0.1, 0.1, 0.12), Color::from_rgb(0.8, 0.8, 0.8)),
                Some(false) => (Color::from_rgb(0.95, 0.95, 0.96), Color::from_rgb(0.2, 0.2, 0.2)),
                None => (BG_CARD, BORDER_COLOR), // Root or setup node
            };

            frame.fill(&circle_path, fill_color);
            frame.stroke(
                &circle_path,
                Stroke {
                    style: canvas::Style::Solid(border_color),
                    width: 1.5,
                    ..Default::default()
                },
            );

            // Move Number inside Node with high contrast text
            if let Some(move_num) = layout.move_number {
                let text_color = match layout.is_black {
                    Some(true) => Color::from_rgb(0.98, 0.98, 1.0),   // White number on Black stone
                    Some(false) => Color::from_rgb(0.08, 0.08, 0.10), // Black number on White stone
                    None => Color::from_rgb(0.80, 0.82, 0.88),
                };

                let move_str = move_num.to_string();
                let font_size = if move_str.len() >= 3 {
                    7.5
                } else if move_str.len() == 2 {
                    9.0
                } else {
                    10.0
                };

                frame.fill_text(Text {
                    content: move_str,
                    position: layout.pos,
                    color: text_color,
                    size: font_size.into(),
                    align_x: Horizontal::Center.into(),
                    align_y: Vertical::Center,
                    ..Default::default()
                });
            }

            // Badges: Comment badge (small gold dot) or AI badge (small blue dot)
            if layout.has_comment {
                let comment_dot = Path::circle(
                    Point::new(layout.pos.x + NODE_RADIUS * 0.75, layout.pos.y - NODE_RADIUS * 0.75),
                    3.0,
                );
                frame.fill(&comment_dot, ACCENT_GOLD);
            } else if layout.has_analysis {
                let ai_dot = Path::circle(
                    Point::new(layout.pos.x + NODE_RADIUS * 0.75, layout.pos.y - NODE_RADIUS * 0.75),
                    3.0,
                );
                frame.fill(&ai_dot, ACCENT_BLUE);
            }
        }

        vec![frame.into_geometry()]
    }
}

fn layout_subtree(
    tree: &GameTree,
    node_id: NodeId,
    depth: usize,
    col: usize,
    parent_move_count: usize,
    depths: &mut HashMap<NodeId, usize>,
    cols: &mut HashMap<NodeId, usize>,
    move_counts: &mut HashMap<NodeId, usize>,
    max_col: &mut usize,
) {
    depths.insert(node_id, depth);
    cols.insert(node_id, col);

    let node = &tree.nodes[node_id.0];
    let is_move = node.get_property(&PropertyKey::B).is_some()
        || node.get_property(&PropertyKey::W).is_some();
    let cur_move_count = if is_move {
        parent_move_count + 1
    } else {
        parent_move_count
    };
    move_counts.insert(node_id, cur_move_count);

    let children: Vec<NodeId> = tree.children(node_id).map(|n| n.id).collect();
    for (idx, child_id) in children.into_iter().enumerate() {
        let child_col = if idx == 0 {
            col
        } else {
            *max_col += 1;
            *max_col
        };
        layout_subtree(
            tree,
            child_id,
            depth + 1,
            child_col,
            cur_move_count,
            depths,
            cols,
            move_counts,
            max_col,
        );
    }
}

fn compute_tree_layout(tree: &GameTree, offset_y: f32) -> HashMap<NodeId, NodeLayout> {
    let mut map = HashMap::new();
    let mainline_ids: Vec<NodeId> = tree.mainline().map(|n| n.id).collect();

    let mut depths: HashMap<NodeId, usize> = HashMap::new();
    let mut cols: HashMap<NodeId, usize> = HashMap::new();
    let mut move_counts: HashMap<NodeId, usize> = HashMap::new();
    let mut max_col: usize = 0;

    layout_subtree(
        tree,
        tree.root,
        0,
        0,
        0,
        &mut depths,
        &mut cols,
        &mut move_counts,
        &mut max_col,
    );

    for (id, node) in tree.nodes.iter().enumerate() {
        let node_id = NodeId(id);
        let depth = *depths.get(&node_id).unwrap_or(&0);
        let col = *cols.get(&node_id).unwrap_or(&0);

        let x = PADDING + (col as f32) * X_SPACING + NODE_RADIUS;
        let y = PADDING + (depth as f32) * Y_SPACING + NODE_RADIUS + offset_y;

        let is_black = if node.get_property(&PropertyKey::B).is_some() {
            Some(true)
        } else if node.get_property(&PropertyKey::W).is_some() {
            Some(false)
        } else {
            None
        };

        let move_number = if is_black.is_some() {
            let count = *move_counts.get(&node_id).unwrap_or(&0);
            if count > 0 {
                Some(count)
            } else {
                None
            }
        } else {
            None
        };

        map.insert(
            node_id,
            NodeLayout {
                pos: Point::new(x, y),
                is_mainline: mainline_ids.contains(&node_id),
                has_comment: node.get_property(&PropertyKey::C).is_some(),
                has_analysis: node.get_property(&PropertyKey::Winrate).is_some(),
                is_black,
                move_number,
            },
        );
    }

    map
}

/// Computes the required pixel bounding box for the entire GameTree AST layout.
pub fn compute_tree_dimensions(tree: &GameTree) -> (f32, f32) {
    let layout_map = compute_tree_layout(tree, 0.0);
    let mut max_x: f32 = 280.0;
    let mut max_y: f32 = 320.0;

    for layout in layout_map.values() {
        let right = layout.pos.x + NODE_RADIUS + PADDING * 2.0;
        let bottom = layout.pos.y + NODE_RADIUS + PADDING * 2.0;
        if right > max_x {
            max_x = right;
        }
        if bottom > max_y {
            max_y = bottom;
        }
    }

    (max_x, max_y)
}

/// Helper function to build the tree view element with scrollable viewport.
pub fn view_tree_widget<'a>(
    tree: &'a GameTree,
    _state: &'a TreeWidgetState,
) -> Element<'a, Message, Theme, Renderer> {
    let (total_width, total_height) = compute_tree_dimensions(tree);

    let canvas_elem = Canvas::new(TreeProgram::new(tree, 0.0))
        .width(Length::Fixed(total_width))
        .height(Length::Fixed(total_height));

    scrollable(
        container(canvas_elem)
            .width(Length::Fixed(total_width))
            .height(Length::Fixed(total_height)),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .direction(scrollable::Direction::Both {
        vertical: scrollable::Scrollbar::default(),
        horizontal: scrollable::Scrollbar::default(),
    })
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use libgo_core::tree::PropertyValue;
    use std::collections::HashSet;

    #[test]
    fn test_multiple_branches_no_overlap() {
        let mut tree = GameTree::new();
        // Mainline: Root -> M1 -> M2 -> M3 -> M4
        let m1 = tree.add_child(tree.root);
        tree.nodes[m1.0].set_property(PropertyKey::B, PropertyValue::Single("dd".to_string()));
        let m2 = tree.add_child(m1);
        tree.nodes[m2.0].set_property(PropertyKey::W, PropertyValue::Single("pd".to_string()));
        let m3 = tree.add_child(m2);
        tree.nodes[m3.0].set_property(PropertyKey::B, PropertyValue::Single("dp".to_string()));
        let m4 = tree.add_child(m3);
        tree.nodes[m4.0].set_property(PropertyKey::W, PropertyValue::Single("pp".to_string()));

        // Branch A from M1: A1 -> A2 -> A3
        let a1 = tree.add_child(m1);
        tree.nodes[a1.0].set_property(PropertyKey::W, PropertyValue::Single("dc".to_string()));
        let a2 = tree.add_child(a1);
        tree.nodes[a2.0].set_property(PropertyKey::B, PropertyValue::Single("cd".to_string()));
        let a3 = tree.add_child(a2);
        tree.nodes[a3.0].set_property(PropertyKey::W, PropertyValue::Single("cc".to_string()));

        // Branch B from M3: B1 -> B2
        let b1 = tree.add_child(m3);
        tree.nodes[b1.0].set_property(PropertyKey::W, PropertyValue::Single("cq".to_string()));
        let b2 = tree.add_child(b1);
        tree.nodes[b2.0].set_property(PropertyKey::B, PropertyValue::Single("qq".to_string()));

        let layout = compute_tree_layout(&tree, 0.0);

        // Verify all 10 nodes exist in layout
        assert_eq!(layout.len(), 10);

        // Verify that all node positions are strictly unique (no overlaps)
        let mut unique_positions = HashSet::new();
        for (id, node_layout) in &layout {
            let key = (
                (node_layout.pos.x * 10.0).round() as i32,
                (node_layout.pos.y * 10.0).round() as i32,
            );
            assert!(
                unique_positions.insert(key),
                "Collision detected for node {:?} at position ({}, {})",
                id,
                node_layout.pos.x,
                node_layout.pos.y
            );
        }

        // Check that Branch A and Branch B have distinct X coordinates
        let a2_pos = layout.get(&a2).unwrap().pos;
        let b1_pos = layout.get(&b1).unwrap().pos;
        assert_ne!(
            a2_pos.x, b1_pos.x,
            "Branch A and Branch B must be in different columns"
        );
    }
}
