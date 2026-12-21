use super::{EditorInputKind, UiNodeId};

/// View state before input handling. Positions are zero-based Unicode character offsets.
pub(crate) struct EditorInput {
    pub view: UiNodeId,
    pub document_id: u64,
    pub version: u64,
    pub kind: EditorInputKind,
    pub anchor: usize,
    pub head: usize,
    pub selection_start: usize,
    pub selection_end: usize,
    pub line_before: String,
    pub line_after: String,
}
