use std::collections::HashMap;

use crate::contracts::{UiCommand, UiContent, UiNodeId, UiParent, UiPosition};
use crate::tui::c_ui_input::UiInput;
use crate::tui::ui_tree::c_ui_tree::UiTree;
use ratatui::layout::{Position, Rect};

#[derive(Clone, Copy)]
pub(super) struct DialogDrag {
    root: UiNodeId,
    panel: UiNodeId,
    header: UiNodeId,
    grab_offset: Position,
}

impl DialogDrag {
    pub(super) fn start(
        root: UiNodeId,
        position: Position,
        tree: &UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> Option<Self> {
        let UiContent::Dialog {
            panel,
            header: Some(header),
            draggable: true,
            ..
        } = tree.node(root)?.content
        else {
            return None;
        };
        if !rectangles.get(&header)?.contains(position) {
            return None;
        }
        let mut hit = UiInput::node_at(position, tree, rectangles)?;
        if !tree.is_descendant(hit, header) {
            return None;
        }
        // Buttons in the title bar retain their normal click behavior.
        loop {
            if matches!(
                tree.node(hit)?.content,
                UiContent::Button { .. } | UiContent::DragButton { .. }
            ) {
                return None;
            }
            if hit == header {
                break;
            }
            let UiParent::Node(parent) = tree.parent(hit)? else {
                return None;
            };
            hit = parent;
        }
        let area = rectangles.get(&panel)?;
        Some(Self {
            root,
            panel,
            header,
            grab_offset: Position::new(
                position.x.saturating_sub(area.x),
                position.y.saturating_sub(area.y),
            ),
        })
    }

    pub(super) fn is_valid(&self, tree: &UiTree, rectangles: &HashMap<UiNodeId, Rect>) -> bool {
        matches!(tree.node(self.root).map(|node| &node.content),
            Some(UiContent::Dialog {panel, header: Some(header), draggable: true, ..})
            if *panel == self.panel && *header == self.header)
            && rectangles
                .get(&self.panel)
                .is_some_and(|rect| !rect.is_empty())
            && rectangles
                .get(&self.header)
                .is_some_and(|rect| !rect.is_empty())
            && tree.is_descendant(self.header, self.panel)
    }

    pub(super) fn move_to(
        &self,
        position: Position,
        tree: &mut UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) {
        let (Some(bounds), Some(panel), Some(node)) = (
            rectangles.get(&self.root),
            rectangles.get(&self.panel),
            tree.node(self.panel),
        ) else {
            return;
        };
        let mut layout = node.layout;
        // Absolute coordinates are relative to the root, not the terminal screen.
        // Constrain movement so the title bar remains reachable.
        let x = (i32::from(position.x) - i32::from(self.grab_offset.x) - i32::from(bounds.x))
            .clamp(0, i32::from(bounds.width.saturating_sub(panel.width)));
        let y = (i32::from(position.y) - i32::from(self.grab_offset.y) - i32::from(bounds.y))
            .clamp(0, i32::from(bounds.height.saturating_sub(panel.height)));
        layout.position = UiPosition::Absolute { x, y };
        if let Err(error) = tree.apply(UiCommand::SetLayout {
            id: self.panel,
            layout,
        }) {
            let _ = yaglog::Logger::log_error_with("Window drag", error);
        }
    }
}
