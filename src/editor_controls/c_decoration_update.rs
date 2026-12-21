use crate::contracts::{TextDecoration, UiNodeId};

pub(crate) struct DecorationUpdate {
    pub owner: UiNodeId,
    pub document_id: u64,
    pub version: u64,
    pub spans: Vec<TextDecoration>,
}
