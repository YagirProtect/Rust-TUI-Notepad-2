use std::path::PathBuf;

/// File binding and the last successfully saved text, used to detect unsaved edits.
pub(super) struct SavedDocument {
    pub path: PathBuf,
    pub text: Vec<String>,
}
