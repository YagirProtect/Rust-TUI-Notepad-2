/// Consistent text snapshot: all positions belong to the supplied document version.
pub(crate) struct DocumentSnapshot {
    pub document_id: u64,
    pub version: u64,
    pub text: String,
}
