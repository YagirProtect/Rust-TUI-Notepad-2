#[derive(Clone, PartialEq, Eq)]
pub(crate) struct DocumentStatus {
    pub documents: Vec<DocumentStatus>,
    pub outcome: super::DocumentOutcome,
    pub document_id: u64,
    pub version: u64,
    pub dirty: bool,
    pub path: Option<String>,
}
