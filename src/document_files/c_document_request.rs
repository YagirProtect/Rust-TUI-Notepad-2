use super::DocumentOperation;
use crate::contracts::UiNodeId;

pub(crate) struct DocumentRequest {
    pub token: u64,
    pub editor: UiNodeId,
    pub operation: DocumentOperation,
}
