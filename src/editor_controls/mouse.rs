use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};
use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use super::EditorControls;
use crate::contracts::{UiContent, UiNodeId};
use crate::core::c_workspace::Workspace;
use crate::tui::c_ui_input::UiInput;

impl EditorControls {
    pub(crate) fn handle_mouse(
        &mut self,
        mouse: MouseEvent,
        ui_tree: &crate::tui::ui_tree::c_ui_tree::UiTree,
        workspace: &Workspace,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> bool {
        if matches!(
            mouse.kind,
            MouseEventKind::ScrollUp
                | MouseEventKind::ScrollDown
                | MouseEventKind::ScrollLeft
                | MouseEventKind::ScrollRight
        ) {
            self.clicks.reset();
            let Some(id) =
                UiInput::node_at(Position::new(mouse.column, mouse.row), ui_tree, rectangles)
                    .filter(|id| self.editors.contains_key(id))
            else {
                return false;
            };
            let Some(editor) = self.editors.get(&id) else {
                return false;
            };
            let horizontal = matches!(
                mouse.kind,
                MouseEventKind::ScrollLeft | MouseEventKind::ScrollRight
            );
            let previous = if horizontal {
                editor.scroll_column
            } else {
                editor.scroll_line
            };
            let offset = if matches!(
                mouse.kind,
                MouseEventKind::ScrollUp | MouseEventKind::ScrollLeft
            ) {
                previous.saturating_sub(3)
            } else {
                previous.saturating_add(3)
            };
            let orientation = if horizontal {
                crate::contracts::ScrollOrientation::Horizontal
            } else {
                crate::contracts::ScrollOrientation::Vertical
            };
            return self.scroll_to(id, orientation, offset, workspace, rectangles);
        }
        let (id, extend, release) = match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                self.dragging_word = None;
                // Toolbar buttons must not take editor focus.
                let hit =
                    UiInput::node_at(Position::new(mouse.column, mouse.row), ui_tree, rectangles);
                let mut current = hit;
                while let Some(id) = current {
                    if matches!(
                        ui_tree.node(id).map(|node| &node.content),
                        Some(
                            crate::contracts::UiContent::Button { .. }
                                | UiContent::DragButton { .. }
                        )
                    ) {
                        self.dragging_editor = None;
                        self.clicks.reset();
                        return false;
                    }
                    current = match ui_tree.parent(id) {
                        Some(crate::contracts::UiParent::Node(parent)) => Some(parent),
                        _ => None,
                    };
                }
                let previous = self.focused_editor;
                let target = hit.filter(|id| self.editors.contains_key(id));
                self.focused_editor = target;
                self.dragging_editor = target;
                let Some(id) = target else {
                    self.clicks.reset();
                    return previous.is_some();
                };
                (
                    id,
                    previous == Some(id) && mouse.modifiers.contains(KeyModifiers::SHIFT),
                    false,
                )
            }
            MouseEventKind::Drag(MouseButton::Left) | MouseEventKind::Up(MouseButton::Left) => {
                let Some(id) = self.dragging_editor else {
                    return false;
                };
                (
                    id,
                    true,
                    mouse.kind == MouseEventKind::Up(MouseButton::Left),
                )
            }
            MouseEventKind::Moved => return false,
            _ => {
                self.clicks.reset();
                return false;
            }
        };
        if release {
            self.dragging_editor = None;
            self.clicks.release();
        }
        let double = if mouse.kind == MouseEventKind::Down(MouseButton::Left) && !extend {
            self.clicks.press(
                id,
                Position::new(mouse.column, mouse.row),
                std::time::Instant::now(),
            )
        } else {
            false
        };
        if mouse.modifiers.contains(KeyModifiers::SHIFT)
            || mouse.kind == MouseEventKind::Drag(MouseButton::Left)
        {
            self.clicks.reset();
        }
        let Some(area) = rectangles.get(&id).filter(|area| !area.is_empty()) else {
            self.dragging_editor = None;
            return false;
        };
        if self.focused_editor != Some(id) {
            self.dragging_editor = None;
            return false;
        }
        let Some(editor) = self.editors.get_mut(&id) else {
            self.dragging_editor = None;
            return false;
        };
        editor.follow_cursor = true;
        let Some(document) = workspace.document(editor.view.document_id()) else {
            self.dragging_editor = None;
            return false;
        };
        let area = editor.text_area(*area, document.text().len());
        if area.is_empty() {
            self.dragging_editor = None;
            return false;
        }

        // The initial editor retains mouse capture even over a neighboring control.
        if mouse.kind == MouseEventKind::Drag(MouseButton::Left) {
            if mouse.row < area.y {
                editor.scroll_line = editor.scroll_line.saturating_sub(1);
            }
            if mouse.row >= area.bottom()
                && editor.scroll_line + usize::from(area.height) < document.text().len()
            {
                editor.scroll_line += 1;
            }
            if mouse.column < area.x {
                editor.scroll_column = editor.scroll_column.saturating_sub(1);
            }
            if mouse.column >= area.right() {
                editor.scroll_column = editor.scroll_column.saturating_add(1);
            }
        }
        let row = usize::from(mouse.row.saturating_sub(area.y).min(area.height - 1));
        let line = (editor.scroll_line + row).min(document.text().len() - 1);
        let target_column = editor.scroll_column
            + usize::from(mouse.column.saturating_sub(area.x).min(area.width - 1));
        let mut column = 0;
        let mut display_column = 0;
        for grapheme in document.text()[line].graphemes(true) {
            let width = if grapheme == "\t" {
                4 - display_column % 4
            } else {
                UnicodeWidthStr::width(grapheme)
            };
            if display_column + width > target_column {
                break;
            }
            display_column += width;
            column += grapheme.chars().count();
        }
        let Ok(position) = document.line_column_to_position(line, column) else {
            return false;
        };
        if double || self.dragging_word.is_some() {
            let range = crate::text::word_range(&document.text()[line], column);
            let line_start = position - column;
            let range = line_start + range.start..line_start + range.end;
            let original = self
                .dragging_word
                .get_or_insert_with(|| range.clone())
                .clone();
            let (anchor, head) = if range.start < original.start {
                (original.end, range.start)
            } else {
                (original.start, range.end.max(original.end))
            };
            if release {
                self.dragging_word = None;
            }
            return editor
                .view
                .set_cursor(anchor, document.char_count())
                .is_ok()
                && editor
                    .view
                    .extend_selection(head, document.char_count())
                    .is_ok();
        }
        let result = if extend {
            editor
                .view
                .extend_selection(position, document.char_count())
        } else {
            editor.view.set_cursor(position, document.char_count())
        };
        result.is_ok()
    }
}
