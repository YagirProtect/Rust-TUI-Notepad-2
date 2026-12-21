use super::EditorControls;
use crate::contracts::{EditorInput, EditorInputChange, EditorInputKind, UiNodeId};
use crate::core::c_workspace::Workspace;
use crate::core::document::c_transaction::Transaction;
use crate::core::document::e_edit_action::EEditAction;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::Rect;
use std::collections::HashMap;
use std::io;

impl EditorControls {
    pub(crate) fn input_context(
        &self,
        key: KeyEvent,
        workspace: &Workspace,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> Option<EditorInput> {
        if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat)
            || key.modifiers.intersects(
                KeyModifiers::CONTROL
                    | KeyModifiers::ALT
                    | KeyModifiers::SUPER
                    | KeyModifiers::HYPER
                    | KeyModifiers::META,
            )
        {
            return None;
        }
        let kind = match key.code {
            KeyCode::Char(char) if !char.is_control() => EditorInputKind::Text(char),
            KeyCode::Enter => EditorInputKind::Enter,
            KeyCode::Backspace => EditorInputKind::Backspace,
            _ => return None,
        };
        let view = self
            .focused_editor
            .filter(|id| rectangles.get(id).is_some_and(|area| !area.is_empty()))?;
        let control = self.editors.get(&view)?;
        let document = workspace
            .document(control.view.document_id())
            .filter(|doc| !doc.is_generated())?;
        let selection = control.view.selection();
        let range = selection.range();
        let (first_line, first_column) = document.position_to_line_column(range.start).ok()?;
        let (last_line, last_column) = document.position_to_line_column(range.end).ok()?;
        Some(EditorInput {
            view,
            document_id: document.id(),
            version: document.version(),
            kind,
            anchor: selection.anchor(),
            head: selection.head(),
            selection_start: range.start,
            selection_end: range.end,
            line_before: document.text()[first_line]
                .chars()
                .take(first_column)
                .collect(),
            line_after: document.text()[last_line]
                .chars()
                .skip(last_column)
                .collect(),
        })
    }

    pub(crate) fn apply_input_change(
        &mut self,
        input: &EditorInput,
        change: EditorInputChange,
        workspace: &mut Workspace,
    ) -> io::Result<bool> {
        let invalid = || {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid or outdated editor input change",
            )
        };
        let control = self.editors.get(&input.view).ok_or_else(invalid)?;
        let selection = control.view.selection();
        let document = workspace.document(input.document_id).ok_or_else(invalid)?;
        if document.is_generated()
            || control.view.document_id() != input.document_id
            || document.version() != input.version
            || selection.anchor() != input.anchor
            || selection.head() != input.head
        {
            return Err(invalid());
        }
        let mut length = document.char_count();
        let mut actions = Vec::new();
        // Validate the final cursor before changing text so rejection remains atomic.
        for edit in change.edits {
            if edit.range.start > edit.range.end || edit.range.end > length {
                return Err(invalid());
            }
            let text = edit.text.replace("\r\n", "\n").replace('\r', "\n");
            length = (length - (edit.range.end - edit.range.start))
                .checked_add(text.chars().count())
                .ok_or_else(invalid)?;
            if !edit.range.is_empty() {
                actions.push(EEditAction::Delete {
                    range: edit.range.clone().into(),
                });
            }
            if !text.is_empty() {
                actions.push(EEditAction::Insert {
                    position: edit.range.start,
                    text,
                });
            }
        }
        if change.anchor > length || change.head > length {
            return Err(invalid());
        }
        let document = workspace
            .document_mut(input.document_id)
            .ok_or_else(invalid)?;
        document
            .transaction_apply(Transaction::from(actions))
            .map_err(io::Error::other)?;
        let changed = self.process_document_changes();
        if let Some(control) = self.editors.get_mut(&input.view) {
            let moved = control.view.selection().anchor() != change.anchor
                || control.view.selection().head() != change.head
                || !control.follow_cursor;
            control
                .view
                .set_cursor(change.anchor, length)
                .map_err(|_| invalid())?;
            control
                .view
                .extend_selection(change.head, length)
                .map_err(|_| invalid())?;
            control.follow_cursor = true;
            return Ok(changed || moved);
        }
        Ok(changed)
    }
}
