pub(crate) struct DocumentSearchRequest {
    pub token: u64,
    pub document_id: u64,
    pub query: String,
    pub match_case: bool,
}
