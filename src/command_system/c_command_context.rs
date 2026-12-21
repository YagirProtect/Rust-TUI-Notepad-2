use ratatui::layout::Rect;
use std::collections::HashMap;

use crate::clipboard::TextClipboard;
use crate::contracts::UiNodeId;
use crate::core::c_workspace::Workspace;
use crate::editor_controls::EditorControls;

// Dependencies for command execution. The application retains ownership.
pub(crate) struct CommandContext<'a> {
    pub(crate) editors: &'a mut EditorControls,
    pub(crate) workspace: &'a mut Workspace,
    pub(crate) clipboard: &'a mut dyn TextClipboard,
    pub(crate) rectangles: &'a HashMap<UiNodeId, Rect>,
}
