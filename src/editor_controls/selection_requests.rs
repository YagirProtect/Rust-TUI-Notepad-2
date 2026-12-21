use super::{EditorControls, SelectionRequest};
use crate::core::c_workspace::Workspace;
use crate::tui::ui_tree::c_ui_tree::UiTree;

impl EditorControls {
    pub(crate) fn apply_selection(
        &mut self,
        request: SelectionRequest,
        workspace: &Workspace,
        tree: &UiTree,
    ) -> bool {
        if tree.node(request.owner).is_none() || !tree.paint_order().contains(&request.view) {
            return false;
        }
        let Some(document) = workspace.document(request.document_id) else {
            return false;
        };
        if document.version() != request.version {
            return false;
        }
        let length = document.char_count();
        if request.anchor > length || request.head > length {
            return false;
        }
        let Some(control) = self.editors.get_mut(&request.view) else {
            return false;
        };
        if control.view.document_id() != request.document_id {
            return false;
        }
        if control.view.set_cursor(request.anchor, length).is_err()
            || control.view.extend_selection(request.head, length).is_err()
        {
            return false;
        }
        control.follow_cursor = true;
        self.focused_editor = Some(request.view);
        true
    }
}
