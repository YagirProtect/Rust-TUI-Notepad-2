use ratatui::layout::Rect;
use std::collections::HashMap;
use std::io;

use super::{ClipboardAction, EditorControls, HistoryAction};
use crate::clipboard::TextClipboard;
use crate::contracts::UiNodeId;
use crate::core::c_workspace::Workspace;

impl EditorControls {
    pub(crate) fn has_focused_editor(
        &self,
        workspace: &Workspace,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> bool {
        self.focused_control_id(workspace, rectangles).is_some()
    }

    fn focused_control_id(
        &self,
        workspace: &Workspace,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> Option<UiNodeId> {
        self.focused_editor.filter(|id| {
            rectangles.get(id).is_some_and(|area| !area.is_empty())
                && self
                    .editors
                    .get(id)
                    .is_some_and(|control| workspace.document(control.view.document_id()).is_some())
        })
    }

    pub(crate) fn select_all(
        &mut self,
        workspace: &Workspace,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> io::Result<bool> {
        let Some(id) = self.focused_control_id(workspace, rectangles) else {
            return Ok(false);
        };
        let Some(control) = self.editors.get_mut(&id) else {
            return Ok(false);
        };
        let Some(document) = workspace.document(control.view.document_id()) else {
            return Ok(false);
        };
        control.follow_cursor = true;
        let length = document.char_count();
        control
            .view
            .set_cursor(0, length)
            .map_err(io::Error::other)?;
        control
            .view
            .extend_selection(length, length)
            .map_err(io::Error::other)?;
        Ok(true)
    }

    pub(crate) fn transfer_selection(
        &mut self,
        action: ClipboardAction,
        workspace: &mut Workspace,
        rectangles: &HashMap<UiNodeId, Rect>,
        clipboard: &mut dyn TextClipboard,
    ) -> io::Result<bool> {
        let Some(id) = self.focused_control_id(workspace, rectangles) else {
            return Ok(false);
        };
        let Some(control) = self.editors.get_mut(&id) else {
            return Ok(false);
        };
        let range = control.view.selection().range();
        if range.is_empty() {
            return Ok(false);
        }
        let document_id = control.view.document_id();
        let Some(document) = workspace.document(document_id) else {
            return Ok(false);
        };
        let text = document.text_in_range(range).map_err(io::Error::other)?;
        if action == ClipboardAction::Cut && document.is_generated() {
            return Ok(false);
        }
        // A clipboard write failure preserves document text and history.
        clipboard.write_text(&text)?;
        if action == ClipboardAction::Cut {
            let transaction = control.view.backspace_transaction();
            control.follow_cursor = true;
            Ok(self.apply_editor_transaction(workspace, document_id, transaction))
        } else {
            Ok(false)
        }
    }

    pub(crate) fn change_history(
        &mut self,
        action: HistoryAction,
        workspace: &mut Workspace,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> io::Result<bool> {
        let Some(id) = self.focused_control_id(workspace, rectangles) else {
            return Ok(false);
        };
        let Some(editor) = self.editors.get_mut(&id) else {
            return Ok(false);
        };
        let Some(document) = workspace.document_mut(editor.view.document_id()) else {
            return Ok(false);
        };
        if document.is_generated() {
            return Ok(false);
        }
        let reveal = !editor.follow_cursor;
        editor.follow_cursor = true;
        match action {
            HistoryAction::Redo => document.transaction_redo(),
            HistoryAction::Undo => document.transaction_undo(),
        }
        .map_err(io::Error::other)?;
        Ok(self.process_document_changes() || reveal)
    }
}
