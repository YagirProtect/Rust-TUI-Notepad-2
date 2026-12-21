use std::collections::HashMap;

use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};

use crate::contracts::{UiContent, UiEvent, UiNodeId, UiParent};
use crate::tui::c_ui_interaction_state::UiInteractionState;
use crate::tui::ui_tree::c_ui_tree::UiTree;

#[derive(Default)]
pub struct UiInput {
    press_origin: Option<Position>,
    dragging: bool,
    pressed_button: Option<UiNodeId>,
    middle_pressed_button: Option<UiNodeId>,
    mouse_position: Option<Position>,
    state: UiInteractionState,
}

impl UiInput {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel_press(&mut self) {
        self.press_origin = None;
        self.dragging = false;
        self.pressed_button = None;
        self.middle_pressed_button = None;
        self.state.pressed_button = None;
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    #[must_use]
    pub fn state(&self) -> UiInteractionState {
        self.state
    }

    // Repeat hit-testing after tree or geometry changes, even without mouse movement.
    pub fn refresh(&mut self, tree: &UiTree, rectangles: &HashMap<UiNodeId, Rect>) -> bool {
        let previous = self.state;
        self.state.hovered_button = self
            .mouse_position
            .and_then(|position| Self::button_at(position, tree, rectangles));

        if let Some(id) = self.pressed_button {
            let captured = self.dragging
                && matches!(
                    tree.node(id).map(|node| &node.content),
                    Some(UiContent::DragButton { .. })
                );
            if !captured && !Self::button_available(id, tree, rectangles) {
                self.cancel_press();
            }
        }

        self.state.pressed_button = self
            .pressed_button
            .filter(|id| Some(*id) == self.state.hovered_button);
        if self
            .middle_pressed_button
            .is_some_and(|id| !Self::button_available(id, tree, rectangles))
        {
            self.middle_pressed_button = None;
        }
        previous != self.state
    }

    pub fn handle_mouse(
        &mut self,
        mouse: MouseEvent,
        tree: &UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> Option<UiEvent> {
        self.mouse_position = Some(Position::new(mouse.column, mouse.row));
        self.refresh(tree, rectangles);

        let event = match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                self.cancel_press();
                self.press_origin = self.mouse_position;
                self.pressed_button = self.state.hovered_button;

                None
            }

            MouseEventKind::Down(MouseButton::Middle) => {
                self.cancel_press();
                self.middle_pressed_button = self.state.hovered_button;
                None
            }
            MouseEventKind::Up(MouseButton::Middle) => self
                .middle_pressed_button
                .take()
                .filter(|id| Some(*id) == self.state.hovered_button)
                .map(|id| UiEvent::Pointer {
                    id,
                    kind: crate::contracts::UiPointerKind::MiddleClick,
                    x: mouse.column,
                    y: mouse.row,
                    delta_x: 0,
                    delta_y: 0,
                }),
            MouseEventKind::Drag(MouseButton::Middle) => {
                self.middle_pressed_button = None;
                None
            }

            MouseEventKind::Up(MouseButton::Left) => {
                if self.dragging {
                    let target = self.pressed_button;
                    self.cancel_press();
                    return target.map(|id| UiEvent::Pointer {
                        id,
                        kind: crate::contracts::UiPointerKind::DragEnd,
                        x: mouse.column,
                        y: mouse.row,
                        delta_x: 0,
                        delta_y: 0,
                    });
                }
                // take() retrieves and clears the captured press in one operation.
                match (self.pressed_button.take(), self.state.hovered_button) {
                    (Some(pressed), Some(released)) if pressed == released => {
                        tree.node(pressed).and_then(|node| {
                            if let UiContent::Button { action, .. }
                            | UiContent::DragButton { action } = &node.content
                            {
                                Some(UiEvent::ActionInvoked {
                                    id: pressed,
                                    action: action.clone(),
                                })
                            } else {
                                None
                            }
                        })
                    }
                    _ => None,
                }
            }

            MouseEventKind::Drag(MouseButton::Left) => self
                .pressed_button
                .filter(|id| {
                    matches!(
                        tree.node(*id).map(|node| &node.content),
                        Some(UiContent::DragButton { .. })
                    )
                })
                .filter(|_| self.dragging || self.press_origin != self.mouse_position)
                .map(|id| {
                    let kind = if self.dragging {
                        crate::contracts::UiPointerKind::DragMove
                    } else {
                        crate::contracts::UiPointerKind::DragStart
                    };
                    self.dragging = true;
                    UiEvent::Pointer {
                        id,
                        kind,
                        x: mouse.column,
                        y: mouse.row,
                        delta_x: 0,
                        delta_y: 0,
                    }
                }),
            MouseEventKind::Moved if self.dragging || self.middle_pressed_button.is_some() => {
                self.cancel_press();
                None
            }
            _ => Self::wheel_event(mouse, tree, rectangles),
        };
        self.refresh(tree, rectangles);
        event
    }

    fn button_available(id: UiNodeId, tree: &UiTree, rectangles: &HashMap<UiNodeId, Rect>) -> bool {
        if super::clipping::visible_area(id, tree, rectangles).is_empty() {
            return false;
        }
        if !matches!(
            tree.node(id).map(|node| &node.content),
            Some(UiContent::Button { .. } | UiContent::DragButton { .. })
        ) {
            return false;
        }
        let mut current = id;
        loop {
            if !tree.node(current).is_some_and(|node| node.visible)
                || !rectangles
                    .get(&current)
                    .is_some_and(|area| !area.is_empty())
            {
                return false;
            }
            match tree.parent(current) {
                Some(UiParent::Node(parent)) => current = parent,
                Some(UiParent::Region(_) | UiParent::Root) => return true,
                None => return false,
            }
        }
    }

    #[must_use]
    pub fn node_at(
        position: Position,
        tree: &UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> Option<UiNodeId> {
        let mut result = None;
        for id in tree.paint_order() {
            let node = tree.node(id)?;
            if !node.visible {
                continue;
            }
            let Some(area) = rectangles.get(&id) else {
                continue;
            };
            if area.is_empty() {
                continue;
            }
            if super::clipping::visible_area(id, tree, rectangles).contains(position) {
                result = Some(id);
            }
        }
        result
    }

    #[must_use]
    pub fn wheel_event(
        mouse: MouseEvent,
        tree: &UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> Option<UiEvent> {
        let (delta_x, delta_y) = match mouse.kind {
            MouseEventKind::ScrollDown => (0, 1),
            MouseEventKind::ScrollUp => (0, -1),
            MouseEventKind::ScrollLeft => (-1, 0),
            MouseEventKind::ScrollRight => (1, 0),
            _ => return None,
        };
        let mut id = Self::node_at(Position::new(mouse.column, mouse.row), tree, rectangles)?;
        loop {
            if tree.is_wheel_target(id) {
                return Some(UiEvent::Pointer {
                    id,
                    kind: crate::contracts::UiPointerKind::Wheel,
                    x: mouse.column,
                    y: mouse.row,
                    delta_x,
                    delta_y,
                });
            }
            match tree.parent(id) {
                Some(UiParent::Node(parent)) => id = parent,
                _ => return None,
            }
        }
    }

    fn button_at(
        position: Position,
        tree: &UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> Option<UiNodeId> {
        let mut current = Self::node_at(position, tree, rectangles)?;
        loop {
            if matches!(
                &tree.node(current)?.content,
                UiContent::Button { .. } | UiContent::DragButton { .. }
            ) {
                return (Self::button_available(current, tree, rectangles)
                    && rectangles
                        .get(&current)
                        .is_some_and(|area| area.contains(position)))
                .then_some(current);
            }
            match tree.parent(current) {
                Some(UiParent::Node(parent)) => current = parent,
                _ => return None,
            }
        }
    }
}
