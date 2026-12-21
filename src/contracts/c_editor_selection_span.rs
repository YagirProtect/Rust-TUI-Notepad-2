// Terminal-cell range on one visible line: [start_column, end_column).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditorSelectionSpan {
    pub row: u16,
    pub start_column: u16,
    pub end_column: u16,
}
