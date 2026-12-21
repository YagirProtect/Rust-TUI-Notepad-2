use crate::clipboard::SystemClipboard;
use crate::command_system::CommandSystem;
use crate::editor_controls::EditorControls;
use crate::plugins_system::PluginsSystem;
use std::cell::RefCell;
use std::rc::Rc;

use crate::core::c_workspace::Workspace;
use crate::tui::c_ui_renderer::UiRenderer;
use crate::tui::layout::c_ui_layout_engine::UiLayoutEngine;
use crate::tui::ui_tree::c_ui_tree::UiTree;

// Owns application components. Fields are accessible only within the app module.
pub struct App {
    pub(super) exit_requested: bool,
    pub(super) document_files: crate::document_files::DocumentFiles,
    pub(super) command_system: Rc<RefCell<CommandSystem>>,
    pub(super) clipboard: SystemClipboard,
    pub(super) workspace: Workspace,
    pub(super) editor_controls: EditorControls,
    pub(super) ui_tree: UiTree,
    pub(super) plugins_system: PluginsSystem,
    pub(super) layout_engine: UiLayoutEngine,
    pub(super) renderer: UiRenderer,
}

impl Drop for App {
    fn drop(&mut self) {
        self.editor_controls.shutdown(&mut self.workspace);
    }
}
