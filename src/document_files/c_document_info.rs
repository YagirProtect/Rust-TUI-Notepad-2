/// Document metadata for subscribers; reading it neither copies text nor computes dirty state.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct DocumentInfo {
    pub document_id: u64,
    pub version: u64,
    pub path: Option<String>,
    pub read_only: bool,
}
