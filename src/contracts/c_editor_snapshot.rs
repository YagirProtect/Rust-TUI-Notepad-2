// Prepared frame data. The TUI does not access Document or EditorView.
use super::EditorSelectionSpan;
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EditorSnapshot {
    pub first_line: usize,
    pub gutter_width: u16,
    pub lines: Vec<String>,
    pub scroll_column: usize,
    pub cursor: Option<(u16, u16)>,
    pub selection: Vec<EditorSelectionSpan>,
    pub decorations: Vec<super::EditorTextSpan>,
}

// Reserve at least one text cell even in a very narrow editor.
pub(crate) fn editor_gutter_width(enabled: bool, line_count: usize, width: u16) -> u16 {
    if !enabled {
        return 0;
    }
    let digits = line_count.max(1).ilog10() as u16 + 1;
    (digits + 1).min(width.saturating_sub(1))
}
