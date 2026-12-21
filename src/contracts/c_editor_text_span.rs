use super::UiColor;

/// Prepared terminal-cell range on a visible line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorTextSpan {
    pub row: u16,
    pub start_column: u16,
    pub end_column: u16,
    pub foreground: UiColor,
}
