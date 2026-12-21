use crate::contracts::UiNodeId;

pub(crate) struct SelectionRequest {
    pub owner: UiNodeId,
    pub view: UiNodeId,
    pub document_id: u64,
    pub version: u64,
    pub anchor: usize,
    pub head: usize,
}
