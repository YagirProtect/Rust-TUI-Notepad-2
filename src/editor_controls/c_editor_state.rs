use super::EditorControls;
use crate::contracts::UiNodeId;
use crate::core::c_workspace::Workspace;

/// Active view data; coordinates are zero-based Unicode character offsets.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct EditorState {
    pub view: UiNodeId,
    pub document_id: u64,
    pub version: u64,
    pub line: usize,
    pub column: usize,
    pub position: usize,
    pub anchor: usize,
    pub selected_characters: usize,
    pub characters: usize,
    pub lines: usize,
    pub read_only: bool,
}

impl EditorControls {
    pub(crate) fn active_state(&mut self, workspace: &Workspace) -> Option<EditorState> {
        let view = self.focused_editor?;
        let control = self.editors.get(&view)?;
        let document = workspace.document(control.view.document_id())?;
        let selection = control.view.selection();
        let position = selection.head();
        let version = document.version();
        if let Some(cached) = &self.active_state_cache
            && cached.view == view
            && cached.document_id == document.id()
            && cached.version == version
            && cached.position == position
            && cached.anchor == selection.anchor()
        {
            return Some(cached.clone());
        }
        // Recalculate document length only after text changes, not on cursor movement.
        let characters = self
            .active_state_cache
            .as_ref()
            .filter(|cached| cached.document_id == document.id() && cached.version == version)
            .map_or_else(|| document.char_count(), |cached| cached.characters);
        let (line, column) = document.position_to_line_column(position).ok()?;
        let state = EditorState {
            view,
            document_id: control.view.document_id(),
            version,
            line,
            column,
            position,
            anchor: selection.anchor(),
            selected_characters: selection.len(),
            characters,
            lines: document.text().len(),
            read_only: document.is_generated(),
        };
        self.active_state_cache = Some(state.clone());
        Some(state)
    }
}
