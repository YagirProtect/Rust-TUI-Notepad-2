use crate::document_files::DocumentStatus;
use crate::editor_controls::EditorState;

/// The combined state delivered to a subscriber, retained to suppress duplicate updates.
#[derive(Clone, PartialEq, Eq)]
pub(super) struct PublishedEditorState {
    pub editor: Option<EditorState>,
    pub document: Option<DocumentStatus>,
}
