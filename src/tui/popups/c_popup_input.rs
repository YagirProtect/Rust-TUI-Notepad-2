use super::PopupEventResult;
use super::c_dialog_drag::DialogDrag;
use crate::contracts::{UiCommand, UiContent, UiEvent, UiNodeId};
use crate::tui::c_ui_input::UiInput;
use crate::tui::c_ui_interaction_state::UiInteractionState;
use crate::tui::ui_tree::c_ui_tree::UiTree;
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind};
use ratatui::layout::{Position, Rect};
use std::collections::HashMap;

// Shared Popup/Dialog handling: backdrop, panel, input capture, and closing.
// The control knows nothing about documents, plugins, or App.
#[derive(Default)]
pub(crate) struct PopupInput {
    active: Option<UiNodeId>,
    selected: Option<UiNodeId>,
    focused_input: Option<UiNodeId>,
    input: UiInput,
    drag: Option<DialogDrag>,
    clicks: crate::tui::c_click_tracker::ClickTracker,
}

impl PopupInput {
    pub(crate) fn refresh(
        &mut self,
        tree: &mut UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> bool {
        let mut closed = false;
        // A popup whose anchor disappeared must not leave a fullscreen input capture behind.
        while let Some(root) = tree.top_popup() {
            let panel_visible = match tree.node(root).map(|node| &node.content) {
                // Dialogs remain modal even in a tiny or minimized terminal.
                // Unlike menus, they do not depend on an anchor remaining present.
                Some(UiContent::Dialog { .. }) => true,
                Some(UiContent::Popup { panel }) => {
                    rectangles.get(panel).is_some_and(|area| !area.is_empty())
                }
                _ => false,
            };
            if panel_visible {
                break;
            }
            if !self.close(root, tree) {
                break;
            }
            closed = true;
        }
        let active = tree.top_popup();
        if self.active != active {
            self.clicks.reset();
            self.active = active;
            self.selected = None;
            self.input.reset();
            self.drag = None;
        }
        if self
            .drag
            .is_some_and(|drag| !drag.is_valid(tree, rectangles))
        {
            self.drag = None;
            self.input.reset();
        }
        self.input.refresh(tree, rectangles);
        if self
            .selected
            .is_some_and(|id| !rectangles.get(&id).is_some_and(|rect| !rect.is_empty()))
        {
            self.selected = None;
        }
        if self.selected.is_none()
            && let Some(root) = self.active
            && matches!(
                tree.node(root).map(|node| &node.content),
                Some(UiContent::Dialog { .. })
            )
        {
            self.selected = Self::focus_targets(root, tree, rectangles).first().copied();
        }
        self.focused_input = self
            .selected
            .filter(|id| super::text_fields::is_field(*id, tree));
        closed
    }

    pub(crate) fn is_open(&self) -> bool {
        self.active.is_some()
    }

    pub(crate) fn state(&self) -> UiInteractionState {
        let mut state = self.input.state();
        state.focused_button = self.selected.filter(|id| Some(*id) != self.focused_input);
        state.focused_input = self.focused_input;
        state
    }

    pub(crate) fn handle_event(
        &mut self,
        event: &Event,
        tree: &mut UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> PopupEventResult {
        let closed = self.refresh(tree, rectangles);
        if closed {
            return PopupEventResult {
                closed: true,
                consumed: matches!(event, Event::Mouse(_) | Event::Key(_) | Event::Paste(_)),
                action: None,
            };
        }
        let Some(root) = self.active else {
            return PopupEventResult::default();
        };
        let mut result = PopupEventResult::default();
        let modal = matches!(
            tree.node(root).map(|node| &node.content),
            Some(UiContent::Dialog { .. })
        );
        match event {
            Event::Mouse(mouse) => {
                result.consumed = true;
                let position = Position::new(mouse.column, mouse.row);
                if let Some(drag) = self.drag.take() {
                    match mouse.kind {
                        MouseEventKind::Drag(MouseButton::Left) => {
                            drag.move_to(position, tree, rectangles);
                            self.drag = Some(drag);
                            return result;
                        }
                        MouseEventKind::Up(MouseButton::Left) => {
                            drag.move_to(position, tree, rectangles);
                            return result;
                        }
                        _ => self.input.reset(),
                    }
                }
                if mouse.kind == MouseEventKind::Down(MouseButton::Left)
                    && let Some(drag) = DialogDrag::start(root, position, tree, rectangles)
                {
                    self.drag = Some(drag);
                    self.input.reset();
                    return result;
                }
                let panel = match tree.node(root).map(|node| &node.content) {
                    Some(UiContent::Popup { panel } | UiContent::Dialog { panel, .. }) => *panel,
                    _ => return result,
                };
                let inside = rectangles
                    .get(&panel)
                    .is_some_and(|rect| rect.contains(Position::new(mouse.column, mouse.row)));
                if !inside
                    && matches!(
                        mouse.kind,
                        MouseEventKind::ScrollUp
                            | MouseEventKind::ScrollDown
                            | MouseEventKind::ScrollLeft
                            | MouseEventKind::ScrollRight
                    )
                {
                    return result;
                }
                if inside && let Some(event) = UiInput::wheel_event(*mouse, tree, rectangles) {
                    let _ = self.input.handle_mouse(*mouse, tree, rectangles);
                    result.action = Some(event);
                    return result;
                }
                if matches!(
                    mouse.kind,
                    MouseEventKind::Down(
                        MouseButton::Left | MouseButton::Right | MouseButton::Middle
                    )
                ) && !inside
                {
                    self.clicks.reset();
                    if !modal {
                        result.closed = self.close(root, tree);
                    }
                    return result;
                }
                result.action = self
                    .input
                    .handle_mouse(*mouse, tree, rectangles)
                    .filter(|event| {
                        let id = match event {
                            UiEvent::ActionInvoked { id, .. } | UiEvent::Pointer { id, .. } => id,
                            _ => return false,
                        };
                        tree.is_descendant(*id, root)
                    });
                if inside && mouse.kind == MouseEventKind::Down(MouseButton::Left) {
                    let target = super::text_fields::target_at(position, tree, rectangles);
                    let current = target.filter(|id| super::text_fields::is_field(*id, tree));
                    let previous = self.focused_input;
                    let column = current.and_then(|id| {
                        let area = rectangles.get(&id)?;
                        Some(crate::tui::text_inputs::cursor_at(
                            &tree.node(id)?.content,
                            *area,
                            position.x.saturating_sub(area.x),
                            position.y.saturating_sub(area.y),
                            previous == Some(id),
                        ))
                    });
                    self.selected = target;
                    self.focused_input = current;
                    if previous != current {
                        result.action = Some(UiEvent::InputFocusChanged {
                            previous,
                            current,
                            column,
                        });
                    } else if let Some(id) = current {
                        let double = self.clicks.press(id, position, std::time::Instant::now());
                        result.action = Some(UiEvent::InputKey {
                            id,
                            key: if double { "word" } else { "click" }.into(),
                            text: column.map(|column| column.to_string()),
                        });
                    }
                    if previous != current {
                        self.clicks.reset();
                        if let Some(id) = current {
                            self.clicks.press(id, position, std::time::Instant::now());
                        }
                    }
                }
                if mouse.kind == MouseEventKind::Up(MouseButton::Left) {
                    self.clicks.release();
                }
                if matches!(mouse.kind, MouseEventKind::Drag(_)) {
                    self.clicks.reset();
                }
            }
            Event::Key(key) => {
                self.clicks.reset();
                result.consumed = true;
                self.drag = None;
                if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
                    return result;
                }
                if let Some(id) = self.focused_input
                    && !matches!(key.code, KeyCode::Tab | KeyCode::BackTab)
                {
                    if key.code == KeyCode::Esc && key.kind == KeyEventKind::Press {
                        self.selected = None;
                        self.focused_input = None;
                        result.action = Some(UiEvent::InputKey {
                            id,
                            key: "cancel".into(),
                            text: None,
                        });
                    } else if let Some((name, text)) = super::text_fields::key(key) {
                        result.action = Some(UiEvent::InputKey {
                            id,
                            key: name,
                            text,
                        });
                    }
                    return result;
                }
                if key.code != KeyCode::Esc
                    && key.code != KeyCode::Tab
                    && key.code != KeyCode::BackTab
                    && key.code != KeyCode::Enter
                    && let Some(UiContent::Dialog {
                        input: Some(id), ..
                    }) = tree.node(root).map(|node| &node.content)
                    && rectangles.get(id).is_some_and(|area| !area.is_empty())
                {
                    let (name, text) = match key.code {
                        KeyCode::Char(c)
                            if !key.modifiers.intersects(
                                KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER,
                            ) =>
                        {
                            ("text", Some(c.to_string()))
                        }
                        KeyCode::Backspace => ("backspace", None),
                        KeyCode::Delete => ("delete", None),
                        KeyCode::Left => ("left", None),
                        KeyCode::Right => ("right", None),
                        KeyCode::Home => ("home", None),
                        KeyCode::End => ("end", None),
                        KeyCode::Enter => ("enter", None),
                        _ => return result,
                    };
                    result.action = Some(UiEvent::InputKey {
                        id: *id,
                        key: name.into(),
                        text,
                    });
                    return result;
                }
                match key.code {
                    KeyCode::Esc if key.kind == KeyEventKind::Press => {
                        result.closed = self.close(root, tree);
                        if modal && result.closed {
                            result.action = Some(UiEvent::ActionInvoked {
                                id: root,
                                action: "cancel".to_owned(),
                            });
                        }
                    }
                    KeyCode::Down
                    | KeyCode::Up
                    | KeyCode::Left
                    | KeyCode::Right
                    | KeyCode::Tab
                    | KeyCode::BackTab => {
                        let focus_targets = Self::focus_targets(root, tree, rectangles);
                        if focus_targets.is_empty() {
                            return result;
                        }
                        let backwards =
                            matches!(key.code, KeyCode::Up | KeyCode::Left | KeyCode::BackTab)
                                || key.modifiers.contains(KeyModifiers::SHIFT);
                        let next = match self
                            .selected
                            .and_then(|id| focus_targets.iter().position(|button| *button == id))
                        {
                            Some(index) if backwards => {
                                (index + focus_targets.len() - 1) % focus_targets.len()
                            }
                            Some(index) => (index + 1) % focus_targets.len(),
                            None if backwards => focus_targets.len() - 1,
                            None => 0,
                        };
                        let previous = self.focused_input;
                        self.selected = focus_targets.get(next).copied();
                        self.focused_input = self
                            .selected
                            .filter(|id| super::text_fields::is_field(*id, tree));
                        if previous != self.focused_input {
                            result.action = Some(UiEvent::InputFocusChanged {
                                previous,
                                current: self.focused_input,
                                column: None,
                            });
                        }
                        self.input.reset();
                    }
                    KeyCode::Enter | KeyCode::Char(' ') if key.kind == KeyEventKind::Press => {
                        if let Some(id) = self.selected
                            && let Some(
                                UiContent::Button { action } | UiContent::DragButton { action },
                            ) = tree.node(id).map(|node| &node.content)
                        {
                            result.action = Some(UiEvent::ActionInvoked {
                                id,
                                action: action.clone(),
                            });
                        }
                    }
                    _ => {}
                }
            }
            Event::Paste(text) => {
                self.clicks.reset();
                result.consumed = true;
                if let Some(id) = self.focused_input {
                    result.action = Some(UiEvent::InputKey {
                        id,
                        key: "text".into(),
                        text: Some(text.clone()),
                    });
                    return result;
                }
                if let Some(UiContent::Dialog {
                    input: Some(id), ..
                }) = tree.node(root).map(|node| &node.content)
                {
                    result.action = Some(UiEvent::InputKey {
                        id: *id,
                        key: "text".into(),
                        text: Some(text.clone()),
                    });
                }
            }
            Event::FocusLost => {
                self.clicks.reset();
                self.drag = None;
                if !modal {
                    result.closed = self.close(root, tree);
                }
                self.input.reset();
            }
            Event::Resize(..) => {
                self.clicks.reset();
                self.drag = None;
                self.input.reset();
            }
            _ => {}
        }
        result
    }

    fn close(&mut self, root: UiNodeId, tree: &mut UiTree) -> bool {
        let command = if matches!(
            tree.node(root).map(|node| &node.content),
            Some(UiContent::Dialog { .. })
        ) {
            UiCommand::CloseDialog { id: root }
        } else {
            UiCommand::ClosePopup { id: root }
        };
        if let Err(error) = tree.apply(command) {
            let _ = yaglog::Logger::log_error_with("Popup close", error);
            return false;
        }
        self.active = None;
        self.selected = None;
        self.focused_input = None;
        self.input.reset();
        self.drag = None;
        true
    }

    fn focus_targets(
        root: UiNodeId,
        tree: &UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> Vec<UiNodeId> {
        let mut focus_targets: Vec<_> = tree
            .paint_order()
            .into_iter()
            .filter(|id| {
                tree.is_descendant(*id, root)
                    && matches!(
                        tree.node(*id).map(|node| &node.content),
                        Some(
                            UiContent::Button { .. }
                                | UiContent::DragButton { .. }
                                | UiContent::TextInput { .. }
                        )
                    )
                    && rectangles.get(id).is_some_and(|rect| !rect.is_empty())
            })
            .collect();
        if let Some(UiContent::Dialog {
            header: Some(header),
            ..
        }) = tree.node(root).map(|node| &node.content)
        {
            // Focus the main window action before the title-bar close button.
            focus_targets.sort_by_key(|id| tree.is_descendant(*id, *header));
        }
        focus_targets
    }
}
