use super::ui_tree::c_ui_tree::UiTree;
use crate::contracts::{UiContent, UiNodeId, UiParent};
use ratatui::layout::Rect;
use std::collections::HashMap;

// Shared visible area for rendering, hit-testing, and geometry notifications.
pub(crate) fn visible_area(
    id: UiNodeId,
    tree: &UiTree,
    rectangles: &HashMap<UiNodeId, Rect>,
) -> Rect {
    let Some(mut area) = rectangles.get(&id).copied() else {
        return Rect::default();
    };
    let mut node = id;
    while let Some(UiParent::Node(parent)) = tree.parent(node) {
        if matches!(
            tree.node(parent).map(|node| &node.content),
            Some(UiContent::MaskedRow)
        ) {
            area = area.intersection(rectangles.get(&parent).copied().unwrap_or_default());
        }
        node = parent;
    }
    area
}
