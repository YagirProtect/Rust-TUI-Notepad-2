use crate::core::document::e_edit_action::EEditAction;

#[derive(Clone)]
pub struct DocumentChangedData {
    pub doc_id: u64,
    pub version_before: u64,
    pub version_after: u64,
    pub edits: Vec<EEditAction>,
}

impl DocumentChangedData {
    #[must_use]
    pub fn new(
        doc_id: u64,
        version_before: u64,
        version_after: u64,
        edits: Vec<EEditAction>,
    ) -> Self {
        Self {
            doc_id,
            version_before,
            version_after,
            edits,
        }
    }
}
