use crate::core::view::c_editor_view::EditorView;

// State for one control instance. The document text remains in Workspace.
pub(super) struct EditorControl {
    pub(super) view: EditorView,
    pub(super) scroll_line: usize,
    pub(super) scroll_column: usize,
    pub(super) follow_cursor: bool,
    pub(super) line_numbers: bool,
}

impl EditorControl {
    pub(super) fn text_area(
        &self,
        mut area: ratatui::layout::Rect,
        line_count: usize,
    ) -> ratatui::layout::Rect {
        let gutter =
            crate::contracts::editor_gutter_width(self.line_numbers, line_count, area.width);
        area.x += gutter;
        area.width -= gutter;
        area
    }

    pub(super) fn new(document_id: u64) -> Self {
        Self {
            view: EditorView::new(document_id),
            scroll_line: 0,
            scroll_column: 0,
            follow_cursor: true,
            line_numbers: false,
        }
    }
}
