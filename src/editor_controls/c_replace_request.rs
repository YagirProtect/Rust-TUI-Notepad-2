use crate::contracts::UiNodeId;
use std::ops::Range;

pub(crate) struct ReplaceRequest {
    pub token: u64,
    pub owner: UiNodeId,
    pub view: UiNodeId,
    pub document_id: u64,
    pub version: u64,
    pub query: String,
    pub replacement: String,
    pub match_case: bool,
    /// None replaces all matches; Some replaces only this exact current match.
    pub range: Option<Range<usize>>,
}
