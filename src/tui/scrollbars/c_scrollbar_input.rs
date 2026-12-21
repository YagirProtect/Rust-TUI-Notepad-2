use super::ScrollBarDrag;
use crate::contracts::{ScrollBarSnapshot, ScrollOrientation, UiContent, UiEvent, UiNodeId};
use crate::tui::c_ui_input::UiInput;
use crate::tui::ui_tree::c_ui_tree::UiTree;
use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};
use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct ScrollBarInput {
    drag: Option<ScrollBarDrag>,
}

impl ScrollBarInput {
    pub(crate) fn cancel(&mut self) {
        self.drag = None;
    }

    pub(crate) fn refresh(
        &mut self,
        tree: &UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
        snapshots: &HashMap<UiNodeId, ScrollBarSnapshot>,
    ) {
        let Some(drag) = &self.drag else { return };
        let binding_matches = matches!(
            tree.node(drag.id).map(|node| &node.content),
            Some(UiContent::ScrollBar { target, orientation, .. })
                if *target == drag.target && *orientation == drag.orientation
        );
        let visible = rectangles
            .get(&drag.id)
            .is_some_and(|area| !area.is_empty());
        if !binding_matches || !visible || !snapshots.contains_key(&drag.id) {
            self.cancel();
        }
    }

    // Some consumes the mouse even when the offset is unchanged: clicking a scrollbar
    // must not reset the associated editor's focus or selection.
    pub(crate) fn handle_mouse(
        &mut self,
        mouse: MouseEvent,
        tree: &UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
        snapshots: &HashMap<UiNodeId, ScrollBarSnapshot>,
    ) -> Option<UiEvent> {
        self.refresh(tree, rectangles, snapshots);
        if matches!(
            mouse.kind,
            MouseEventKind::Drag(MouseButton::Left) | MouseEventKind::Up(MouseButton::Left)
        ) {
            let drag = self.drag.as_ref()?;
            let area = *rectangles.get(&drag.id)?;
            let snapshot = snapshots.get(&drag.id)?;
            let (position, track) = coordinate(mouse, area, drag.orientation);
            let (_, length) = snapshot.metrics.thumb(track);
            let travel = track.saturating_sub(length);
            let thumb_start = position
                .saturating_sub(drag.grab.min(length.saturating_sub(1)))
                .min(travel);
            let offset = if travel == 0 {
                0
            } else {
                ((thumb_start as u128 * snapshot.metrics.max_offset() as u128
                    + (travel / 2) as u128)
                    / travel as u128) as usize
            };
            let event = UiEvent::ScrollRequested {
                target: drag.target,
                orientation: drag.orientation,
                offset,
            };
            if mouse.kind == MouseEventKind::Up(MouseButton::Left) {
                self.cancel();
            }
            return Some(event);
        }
        if !matches!(
            mouse.kind,
            MouseEventKind::Down(MouseButton::Left)
                | MouseEventKind::ScrollUp
                | MouseEventKind::ScrollDown
                | MouseEventKind::ScrollLeft
                | MouseEventKind::ScrollRight
        ) {
            return None;
        }
        if mouse.kind == MouseEventKind::Down(MouseButton::Left) {
            self.cancel();
        }
        let id = UiInput::node_at(Position::new(mouse.column, mouse.row), tree, rectangles)?;
        let UiContent::ScrollBar {
            target,
            orientation,
            ..
        } = tree.node(id)?.content
        else {
            return None;
        };
        let snapshot = snapshots.get(&id)?;
        let area = *rectangles.get(&id)?;
        let (position, track) = coordinate(mouse, area, orientation);
        let (start, length) = snapshot.metrics.thumb(track);
        let offset = match mouse.kind {
            MouseEventKind::ScrollUp | MouseEventKind::ScrollLeft => {
                snapshot.metrics.offset.saturating_sub(3)
            }
            MouseEventKind::ScrollDown | MouseEventKind::ScrollRight => {
                snapshot.metrics.offset.saturating_add(3)
            }
            _ if position >= start && position < start + length => {
                self.drag = Some(ScrollBarDrag {
                    id,
                    target,
                    orientation,
                    grab: position - start,
                });
                snapshot.metrics.offset
            }
            _ if position < start => snapshot
                .metrics
                .offset
                .saturating_sub(snapshot.metrics.viewport_length),
            _ => snapshot
                .metrics
                .offset
                .saturating_add(snapshot.metrics.viewport_length),
        }
        .min(snapshot.metrics.max_offset());
        Some(UiEvent::ScrollRequested {
            target,
            orientation,
            offset,
        })
    }
}

fn coordinate(mouse: MouseEvent, area: Rect, orientation: ScrollOrientation) -> (usize, usize) {
    match orientation {
        ScrollOrientation::Vertical => (
            usize::from(mouse.row.saturating_sub(area.y)),
            usize::from(area.height),
        ),
        ScrollOrientation::Horizontal => (
            usize::from(mouse.column.saturating_sub(area.x)),
            usize::from(area.width),
        ),
    }
}
