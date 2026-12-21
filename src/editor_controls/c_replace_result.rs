pub(crate) struct ReplaceResult {
    pub document_id: u64,
    pub version: u64,
    pub count: usize,
    pub position: usize,
}
