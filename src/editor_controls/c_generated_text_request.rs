use crate::contracts::UiNodeId;

pub(crate) struct GeneratedTextRequest {
    pub(crate) token: u64,
    pub(crate) view: UiNodeId,
    pub(crate) text: String,
    pub(crate) expected_document: Option<u64>,
}
