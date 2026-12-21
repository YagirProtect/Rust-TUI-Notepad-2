use super::{EditorControls, ReplaceRequest, ReplaceResult};
use crate::core::c_workspace::Workspace;
use crate::core::document::c_transaction::Transaction;
use crate::core::document::e_edit_action::EEditAction;
use crate::tui::ui_tree::c_ui_tree::UiTree;
use std::io;

impl EditorControls {
    pub(crate) fn replace_matches(
        &mut self,
        request: &ReplaceRequest,
        workspace: &mut Workspace,
        tree: &UiTree,
    ) -> io::Result<ReplaceResult> {
        let invalid = || io::Error::other("Editor or document has changed; search again");
        if tree.node(request.owner).is_none() || !tree.paint_order().contains(&request.view) {
            return Err(invalid());
        }
        let control = self.editors.get(&request.view).ok_or_else(invalid)?;
        let document = workspace
            .document(request.document_id)
            .ok_or_else(invalid)?;
        if control.view.document_id() != request.document_id
            || document.version() != request.version
        {
            return Err(invalid());
        }
        if document.is_generated() {
            return Err(io::Error::other("Document is read-only"));
        }
        let query = request.query.replace("\r\n", "\n").replace('\r', "\n");
        let replacement = request
            .replacement
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        let mut matches = document.find_matches(&query, request.match_case);
        if let Some(range) = &request.range {
            if !matches.contains(range) {
                return Err(invalid());
            }
            matches.retain(|candidate| candidate == range);
        }
        let count = matches.len();
        let position = matches
            .first()
            .map(|range| range.start + replacement.chars().count())
            .unwrap_or_else(|| control.view.selection().head());
        let mut actions = Vec::new();
        // Apply from the end so remaining match coordinates stay unchanged.
        // Store the entire replacement as one history transaction.
        for range in matches.into_iter().rev() {
            if document
                .text_in_range(range.clone())
                .map_err(|_| invalid())?
                == replacement
            {
                continue;
            }
            actions.push(EEditAction::Delete {
                range: range.clone().into(),
            });
            if !replacement.is_empty() {
                actions.push(EEditAction::Insert {
                    position: range.start,
                    text: replacement.clone(),
                });
            }
        }
        let document = workspace
            .document_mut(request.document_id)
            .ok_or_else(invalid)?;
        document
            .transaction_apply(Transaction::from(actions))
            .map_err(io::Error::other)?;
        let version = document.version();
        let length = document.char_count();
        self.process_document_changes();
        self.cancel_drag();
        if let Some(control) = self.editors.get_mut(&request.view) {
            control
                .view
                .set_cursor(position, length)
                .map_err(|_| invalid())?;
            control.follow_cursor = true;
        }
        self.focused_editor = Some(request.view);
        Ok(ReplaceResult {
            document_id: request.document_id,
            version,
            count,
            position,
        })
    }
}
