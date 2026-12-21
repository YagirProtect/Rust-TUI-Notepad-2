use super::TextEdit;

/// Edits run sequentially in one transaction; apply the final selection afterward.
pub(crate) struct EditorInputChange {
    pub edits: Vec<TextEdit>,
    pub anchor: usize,
    pub head: usize,
}
