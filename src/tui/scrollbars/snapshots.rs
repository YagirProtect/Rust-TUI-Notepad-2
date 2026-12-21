use crate::contracts::{ScrollBarSnapshot, ScrollViewport, UiContent, UiNodeId};
use crate::tui::ui_tree::c_ui_tree::UiTree;
use ratatui::layout::Rect;
use std::collections::HashMap;

pub(crate) fn scrollbar_snapshots(
    tree: &UiTree,
    rectangles: &HashMap<UiNodeId, Rect>,
    viewports: &HashMap<UiNodeId, ScrollViewport>,
) -> HashMap<UiNodeId, ScrollBarSnapshot> {
    tree.nodes()
        .filter_map(|node| {
            let UiContent::ScrollBar {
                target,
                orientation,
                ..
            } = node.content
            else {
                return None;
            };
            let area = rectangles.get(&node.id)?;
            if area.is_empty() {
                return None;
            }
            Some((
                node.id,
                ScrollBarSnapshot {
                    orientation,
                    metrics: viewports.get(&target)?.metrics(orientation),
                },
            ))
        })
        .collect()
}
