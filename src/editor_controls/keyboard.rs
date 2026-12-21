use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use std::collections::HashMap;

use super::EditorControls;
use crate::contracts::UiNodeId;
use crate::core::c_workspace::Workspace;
use crate::core::document::c_transaction::Transaction;
use crate::core::view::c_editor_view::EDirection;

impl EditorControls {
    pub(crate) fn handle_key(
        &mut self,
        key: KeyEvent,
        workspace: &mut Workspace,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> bool {
        self.cancel_drag();
        if matches!(key.code, KeyCode::Tab | KeyCode::BackTab) {
            let mut ids: Vec<_> = self
                .editors
                .keys()
                .copied()
                .filter(|id| rectangles.get(id).is_some_and(|area| !area.is_empty()))
                .collect();
            ids.sort_by_key(|id| id.0);
            if ids.is_empty() {
                return false;
            }
            let backwards =
                key.code == KeyCode::BackTab || key.modifiers.contains(KeyModifiers::SHIFT);
            let index = match self
                .focused_editor
                .and_then(|id| ids.iter().position(|candidate| *candidate == id))
            {
                Some(index) if backwards => (index + ids.len() - 1) % ids.len(),
                Some(index) => (index + 1) % ids.len(),
                None if backwards => ids.len() - 1,
                None => 0,
            };
            let id = ids[index];
            let Some(control) = self.editors.get_mut(&id) else {
                return false;
            };
            control.follow_cursor = true;
            self.focused_editor = Some(id);
            return true;
        }

        let Some(id) = self
            .focused_editor
            .filter(|id| rectangles.get(id).is_some_and(|area| !area.is_empty()))
        else {
            return false;
        };
        let Some(control) = self.editors.get_mut(&id) else {
            return false;
        };
        let document_id = control.view.document_id();
        if key.modifiers.intersects(
            KeyModifiers::ALT
                | KeyModifiers::CONTROL
                | KeyModifiers::SUPER
                | KeyModifiers::HYPER
                | KeyModifiers::META,
        ) {
            return false;
        }

        let Some(document) = workspace.document(document_id) else {
            return false;
        };
        if document.is_generated()
            && matches!(
                key.code,
                KeyCode::Char(_) | KeyCode::Enter | KeyCode::Backspace | KeyCode::Delete
            )
        {
            return false;
        }
        let transaction = match key.code {
            KeyCode::Char(ch) if !ch.is_control() => {
                control.view.insert_transaction(ch.to_string())
            }
            KeyCode::Enter => control.view.insert_transaction("\n".to_owned()),
            KeyCode::Backspace => control.view.backspace_transaction(),
            KeyCode::Delete => control.view.delete_transaction(document.char_count()),
            _ => {
                let direction = match key.code {
                    KeyCode::Left => EDirection::Left,
                    KeyCode::Right => EDirection::Right,
                    KeyCode::Up => EDirection::Up,
                    KeyCode::Down => EDirection::Down,
                    _ => return false,
                };
                control.follow_cursor = true;
                return control
                    .view
                    .move_cursor(
                        direction,
                        document,
                        key.modifiers.contains(KeyModifiers::SHIFT),
                    )
                    .is_ok();
            }
        };
        control.follow_cursor = true;
        self.apply_editor_transaction(workspace, document_id, transaction)
    }

    pub(crate) fn handle_paste(
        &mut self,
        text: &str,
        workspace: &mut Workspace,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> bool {
        self.dragging_editor = None;
        if text.is_empty() {
            return false;
        }
        let Some(id) = self
            .focused_editor
            .filter(|id| rectangles.get(id).is_some_and(|area| !area.is_empty()))
        else {
            return false;
        };
        let Some(control) = self.editors.get_mut(&id) else {
            return false;
        };
        if workspace
            .document(control.view.document_id())
            .is_some_and(|doc| doc.is_generated())
        {
            return false;
        }
        // Document stores line breaks as LF between its lines.
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let transaction = control.view.insert_transaction(text);
        let document_id = control.view.document_id();
        control.follow_cursor = true;
        self.apply_editor_transaction(workspace, document_id, transaction)
    }

    pub(super) fn apply_editor_transaction(
        &mut self,
        workspace: &mut Workspace,
        document_id: u64,
        transaction: Transaction,
    ) -> bool {
        let Some(document) = workspace.document_mut(document_id) else {
            return false;
        };
        if let Err(error) = document.transaction_apply(transaction) {
            let _ = yaglog::Logger::log_error_with("Editor transaction", error);
            return false;
        }
        // Update every EditorView, including inactive views, before the next input event.
        self.process_document_changes()
    }
}
