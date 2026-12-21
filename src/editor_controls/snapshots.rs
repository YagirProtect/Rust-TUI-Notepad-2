use super::EditorControls;
use crate::contracts::{EditorSelectionSpan, EditorSnapshot, UiNodeId};
use crate::core::c_workspace::Workspace;
use crate::tui::c_ui_input::UiInput;
use crate::tui::ui_tree::c_ui_tree::UiTree;
use ratatui::layout::{Position, Rect};
use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

impl EditorControls {
    pub(crate) fn snapshots(
        &mut self,
        ui_tree: &UiTree,
        workspace: &Workspace,
        rectangles: &HashMap<UiNodeId, Rect>,
        terminal_focused: bool,
    ) -> HashMap<UiNodeId, EditorSnapshot> {
        let extents = self.content_extents(workspace);
        if self
            .focused_editor
            .is_some_and(|id| !rectangles.get(&id).is_some_and(|area| !area.is_empty()))
        {
            self.focused_editor = None;
        }
        if self
            .dragging_editor
            .is_some_and(|id| !rectangles.get(&id).is_some_and(|area| !area.is_empty()))
        {
            self.dragging_editor = None;
        }
        let mut result = HashMap::new();
        for (id, editor) in &mut self.editors {
            let Some(area) = rectangles.get(id).filter(|area| !area.is_empty()) else {
                continue;
            };
            let Some(document) = workspace.document(editor.view.document_id()) else {
                continue;
            };
            let outer = *area;
            let area = editor.text_area(outer, document.text().len());
            let gutter_width = area.x - outer.x;
            let Ok((line, column)) =
                document.position_to_line_column(editor.view.selection().head())
            else {
                continue;
            };
            let prefix: String = document.text()[line].chars().take(column).collect();
            let display_column = UnicodeWidthStr::width(expand_tabs(&prefix).as_str());
            if editor.follow_cursor {
                editor.scroll_line = editor.scroll_line.min(line);
                if line >= editor.scroll_line + usize::from(area.height) {
                    editor.scroll_line = line + 1 - usize::from(area.height);
                }
                editor.scroll_column = editor.scroll_column.min(display_column);
                if display_column >= editor.scroll_column + usize::from(area.width) {
                    editor.scroll_column = display_column + 1 - usize::from(area.width);
                }
            }
            let Some(extent) = extents.get(id) else {
                continue;
            };
            editor.scroll_line = editor
                .scroll_line
                .min(extent.height.saturating_sub(usize::from(area.height)));
            editor.scroll_column = editor
                .scroll_column
                .min(extent.width.saturating_sub(usize::from(area.width)));
            let visible_column = display_column.saturating_sub(editor.scroll_column);
            let cursor = (terminal_focused
                && !document.is_generated()
                && self.focused_editor == Some(*id)
                && display_column >= editor.scroll_column
                && line >= editor.scroll_line
                && line - editor.scroll_line < usize::from(area.height)
                && visible_column < usize::from(area.width))
            .then(|| (visible_column as u16, (line - editor.scroll_line) as u16))
            .filter(|(column, row)| {
                UiInput::node_at(
                    Position::new(area.x + column, area.y + row),
                    ui_tree,
                    rectangles,
                ) == Some(*id)
            })
            .map(|(column, row)| (column + gutter_width, row));
            let lines: Vec<String> = document
                .text()
                .iter()
                .skip(editor.scroll_line)
                .take(usize::from(area.height))
                .map(|line| expand_tabs(line))
                .collect();
            let mut selection = Vec::new();
            let range = editor.view.selection().range();
            if !range.is_empty()
                && let (Ok((start_line, start_char)), Ok((end_line, end_char))) = (
                    document.position_to_line_column(range.start),
                    document.position_to_line_column(range.end),
                )
            {
                for (row, text) in lines.iter().enumerate() {
                    let line = editor.scroll_line + row;
                    if line < start_line || line > end_line {
                        continue;
                    }
                    let start = if line == start_line {
                        display_column_at(&document.text()[line], start_char)
                    } else {
                        0
                    };
                    // A selected line break occupies one cell after the text.
                    let end = if line == end_line {
                        display_column_at(&document.text()[line], end_char)
                    } else {
                        UnicodeWidthStr::width(text.as_str()) + 1
                    };
                    let start = start
                        .saturating_sub(editor.scroll_column)
                        .min(usize::from(area.width)) as u16;
                    let end = end
                        .saturating_sub(editor.scroll_column)
                        .min(usize::from(area.width)) as u16;
                    if start < end {
                        selection.push(EditorSelectionSpan {
                            row: row as u16,
                            start_column: start + gutter_width,
                            end_column: end + gutter_width,
                        });
                    }
                }
            }
            result.insert(
                *id,
                EditorSnapshot {
                    first_line: editor.scroll_line + 1,
                    gutter_width,
                    lines,
                    scroll_column: editor.scroll_column,
                    cursor,
                    selection,
                    decorations: Vec::new(),
                },
            );
        }
        for (id, snapshot) in &mut result {
            if let Some(document) = self
                .editors
                .get(id)
                .and_then(|editor| workspace.document(editor.view.document_id()))
            {
                self.decorate_snapshot(snapshot, document, rectangles[id].width);
            }
        }
        result
    }
}

pub(super) fn expand_tabs(text: &str) -> String {
    let mut result = String::new();
    let mut width = 0;
    for grapheme in text.graphemes(true) {
        if grapheme == "\t" {
            let count = 4 - width % 4;
            result.extend(std::iter::repeat_n(' ', count));
            width += count;
        } else {
            result.push_str(grapheme);
            width += UnicodeWidthStr::width(grapheme);
        }
    }
    result
}

pub(super) fn display_column_at(text: &str, column: usize) -> usize {
    let prefix: String = text.chars().take(column).collect();
    UnicodeWidthStr::width(expand_tabs(&prefix).as_str())
}
