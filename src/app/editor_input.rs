use super::App;
use crate::contracts::UiNodeId;
use crossterm::event::KeyEvent;
use ratatui::layout::Rect;
use std::collections::HashMap;

impl App {
    // Runs after modal input and shortcut handling, before ordinary EditorControls input.
    pub(super) fn handle_editor_key(
        &mut self,
        key: KeyEvent,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) -> bool {
        if self.plugins_system.has_input_handlers()
            && let Some(input) =
                self.editor_controls
                    .input_context(key, &self.workspace, rectangles)
            && let Some(change) = self.plugins_system.transform_editor_input(&input)
        {
            match self
                .editor_controls
                .apply_input_change(&input, change, &mut self.workspace)
            {
                Ok(changed) => return changed,
                Err(error) => {
                    let _ = yaglog::Logger::log_error_with("Editor input change", error);
                }
            }
        }
        self.editor_controls
            .handle_key(key, &mut self.workspace, rectangles)
    }
}
