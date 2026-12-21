use super::c_document_decorations::DocumentDecorations;
use super::{DecorationUpdate, EditorControls};
use crate::contracts::{EditorSnapshot, EditorTextSpan, TextDecoration};
use crate::core::c_workspace::Workspace;
use crate::tui::ui_tree::c_ui_tree::UiTree;
use std::collections::BTreeMap;
use std::io;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

impl EditorControls {
    pub(crate) fn set_decorations(
        &mut self,
        update: DecorationUpdate,
        workspace: &Workspace,
        tree: &UiTree,
    ) -> io::Result<bool> {
        let Some(document) = workspace.document(update.document_id) else {
            return Ok(false);
        };
        if tree.node(update.owner).is_none() || document.version() != update.version {
            return Ok(false);
        }
        let key = (update.document_id, update.owner);
        if update.spans.is_empty() {
            return Ok(self.decorations.remove(&key).is_some());
        }
        let mut starts = Vec::with_capacity(document.text().len());
        let mut offset = 0;
        for line in document.text() {
            starts.push(offset);
            offset += line.chars().count() + 1;
        }
        let length = offset.saturating_sub(1);
        let mut spans = update.spans;
        spans.sort_by_key(|span| span.range.start);
        let mut previous_end = 0;
        // Validate the entire update first; invalid results must not erase existing decoration.
        for span in &spans {
            if span.range.start >= span.range.end
                || span.range.end > length
                || span.range.start < previous_end
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Text decorations must be nonempty, nonoverlapping character ranges within the document",
                ));
            }
            previous_end = span.range.end;
        }
        let mut lines: BTreeMap<usize, Vec<TextDecoration>> = BTreeMap::new();
        for span in spans {
            let first = starts
                .partition_point(|start| *start <= span.range.start)
                .saturating_sub(1);
            for line in first..starts.len() {
                let start = starts[line];
                if start >= span.range.end {
                    break;
                }
                let end = starts.get(line + 1).map_or(length, |next| next - 1);
                let from = span.range.start.max(start);
                let to = span.range.end.min(end);
                if from < to {
                    lines.entry(line).or_default().push(TextDecoration {
                        range: from - start..to - start,
                        foreground: span.foreground,
                    });
                }
            }
        }
        if lines.is_empty() {
            return Ok(self.decorations.remove(&key).is_some());
        }
        let data = DocumentDecorations {
            version: update.version,
            lines,
        };
        if self.decorations.get(&key) == Some(&data) {
            return Ok(false);
        }
        self.decorations.insert(key, data);
        Ok(true)
    }

    pub(super) fn decorate_snapshot(
        &self,
        snapshot: &mut EditorSnapshot,
        document: &crate::core::document::c_document::Document,
        width: u16,
    ) {
        let mut sources: Vec<_> = self
            .decorations
            .iter()
            .filter(|((id, _), data)| *id == document.id() && data.version == document.version())
            .collect();
        sources.sort_by_key(|((_, owner), _)| owner.0);
        let first = snapshot.first_line - 1;
        let available = usize::from(width.saturating_sub(snapshot.gutter_width));
        for line in first..first + snapshot.lines.len() {
            if !sources
                .iter()
                .any(|(_, data)| data.lines.contains_key(&line))
            {
                continue;
            }
            // Scan the line once instead of recounting every prefix.
            let columns = display_columns(&document.text()[line]);
            for (_, data) in &sources {
                for span in data.lines.get(&line).into_iter().flatten() {
                    let start = columns[span.range.start]
                        .saturating_sub(snapshot.scroll_column)
                        .min(available) as u16;
                    let end = columns[span.range.end]
                        .saturating_sub(snapshot.scroll_column)
                        .min(available) as u16;
                    if start < end {
                        snapshot.decorations.push(EditorTextSpan {
                            row: (line - first) as u16,
                            start_column: start + snapshot.gutter_width,
                            end_column: end + snapshot.gutter_width,
                            foreground: span.foreground,
                        });
                    }
                }
            }
        }
    }
}

fn display_columns(text: &str) -> Vec<usize> {
    let mut result = vec![0];
    let mut width = 0;
    for grapheme in text.graphemes(true) {
        if grapheme == "\t" {
            width += 4 - width % 4;
            result.push(width);
        } else {
            for (offset, character) in grapheme.char_indices() {
                result.push(
                    width + UnicodeWidthStr::width(&grapheme[..offset + character.len_utf8()]),
                );
            }
            width += UnicodeWidthStr::width(grapheme);
        }
    }
    result
}
