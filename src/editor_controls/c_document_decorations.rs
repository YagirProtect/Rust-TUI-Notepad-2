use crate::contracts::TextDecoration;
use std::collections::BTreeMap;

#[derive(PartialEq, Eq)]
pub(super) struct DocumentDecorations {
    pub version: u64,
    // Ranges are already local to each line; rebuild the index when decorations change.
    pub lines: BTreeMap<usize, Vec<TextDecoration>>,
}
