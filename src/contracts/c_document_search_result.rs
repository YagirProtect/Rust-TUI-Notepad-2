use std::ops::Range;

pub(crate) struct DocumentSearchResult {
    pub document_id: u64,
    pub version: u64,
    pub matches: Vec<Range<usize>>,
}
