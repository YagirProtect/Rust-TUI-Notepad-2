use super::EditorControls;
use super::snapshots::expand_tabs;
use crate::contracts::{ScrollExtent, ScrollMetrics, ScrollOrientation, ScrollViewport, UiNodeId};
use crate::core::c_workspace::Workspace;
use crate::core::document::c_document::Document;
use ratatui::layout::Rect;
use std::collections::HashMap;
use unicode_width::UnicodeWidthStr;

impl EditorControls {
    pub(crate) fn content_extents(
        &mut self,
        workspace: &Workspace,
    ) -> HashMap<UiNodeId, ScrollExtent> {
        self.document_extents.retain(|id, _| {
            self.editors
                .values()
                .any(|editor| editor.view.document_id() == *id)
                && workspace.document(*id).is_some()
        });
        let mut result = HashMap::new();
        for (id, editor) in &self.editors {
            let doc_id = editor.view.document_id();
            let Some(document) = workspace.document(doc_id) else {
                continue;
            };
            let version = document.version();
            let cached = self
                .document_extents
                .entry(doc_id)
                .or_insert_with(|| (version, measure_document(document)));
            if cached.0 != version {
                *cached = (version, measure_document(document));
            }
            result.insert(*id, cached.1);
        }
        result
    }

    pub(crate) fn scroll_viewports(
        &self,
        rectangles: &HashMap<UiNodeId, Rect>,
        extents: &HashMap<UiNodeId, ScrollExtent>,
    ) -> HashMap<UiNodeId, ScrollViewport> {
        self.editors
            .iter()
            .filter_map(|(id, editor)| {
                let area = rectangles.get(id).filter(|area| !area.is_empty())?;
                let extent = extents.get(id)?;
                let area = editor.text_area(*area, extent.height);
                Some((
                    *id,
                    ScrollViewport {
                        horizontal: ScrollMetrics::new(
                            extent.width,
                            usize::from(area.width),
                            editor.scroll_column,
                        ),
                        vertical: ScrollMetrics::new(
                            extent.height,
                            usize::from(area.height),
                            editor.scroll_line,
                        ),
                    },
                ))
            })
            .collect()
    }

    pub(crate) fn scroll_to(
        &mut self,
        target: UiNodeId,
        orientation: ScrollOrientation,
        offset: usize,
        workspace: &Workspace,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> bool {
        let Some(area) = rectangles.get(&target).filter(|area| !area.is_empty()) else {
            return false;
        };
        let extents = self.content_extents(workspace);
        let Some(extent) = extents.get(&target) else {
            return false;
        };
        let Some(editor) = self.editors.get_mut(&target) else {
            return false;
        };
        let area = editor.text_area(*area, extent.height);
        editor.follow_cursor = false;
        let (current, max) = match orientation {
            ScrollOrientation::Vertical => (
                &mut editor.scroll_line,
                extent.height.saturating_sub(usize::from(area.height)),
            ),
            ScrollOrientation::Horizontal => (
                &mut editor.scroll_column,
                extent.width.saturating_sub(usize::from(area.width)),
            ),
        };
        let next = offset.min(max);
        let changed = *current != next;
        *current = next;
        changed
    }
}

fn measure_document(document: &Document) -> ScrollExtent {
    let width = document
        .text()
        .iter()
        .map(|line| UnicodeWidthStr::width(expand_tabs(line).as_str()))
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    // The extra cell fits the caret after the last character.
    ScrollExtent {
        width,
        height: document.text().len(),
    }
}
