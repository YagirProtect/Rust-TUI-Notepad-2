use super::{EditorControls, GeneratedTextRequest};
use crate::core::c_workspace::Workspace;
use std::io;

impl EditorControls {
    pub(crate) fn set_generated_text(
        &mut self,
        request: &GeneratedTextRequest,
        workspace: &mut Workspace,
    ) -> io::Result<()> {
        let editor = self
            .editors
            .get(&request.view)
            .ok_or_else(|| io::Error::other("Editor is closed"))?;
        let id = editor.view.document_id();
        if request
            .expected_document
            .is_some_and(|expected| expected != id)
        {
            return Err(io::Error::other("Editor is now bound to another document"));
        }
        let document = workspace
            .document_mut(id)
            .ok_or_else(|| io::Error::other("Document is closed"))?;
        let changed = document
            .replace_generated_text(&request.text)
            .map_err(io::Error::other)?;
        if !changed {
            return Ok(());
        }
        let length = document.char_count();
        self.process_document_changes();
        for editor in self
            .editors
            .values_mut()
            .filter(|editor| editor.view.document_id() == id)
        {
            editor
                .view
                .set_cursor(0, length)
                .map_err(io::Error::other)?;
            editor.follow_cursor = false;
        }
        Ok(())
    }
}
