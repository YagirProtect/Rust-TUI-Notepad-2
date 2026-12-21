//! Compose services and validate plugin UI before entering the terminal session.

use crate::clipboard::SystemClipboard;
use crate::command_system::CommandSystem;
use std::cell::RefCell;
use std::io;
use std::rc::Rc;

use super::App;
use crate::contracts::UiNodeId;
use crate::core::c_workspace::Workspace;
use crate::editor_controls::EditorControls;
use crate::file_system::c_file_system::FileSystem;
use crate::plugins_system::PluginsSystem;
use crate::tui::c_ui_renderer::UiRenderer;
use crate::tui::layout::c_ui_layout_engine::UiLayoutEngine;
use crate::tui::ui_tree::c_ui_tree::UiTree;

impl App {
    pub(crate) fn new(
        arguments: Rc<crate::application_arguments::ApplicationArguments>,
    ) -> io::Result<Self> {
        let file_system = FileSystem::for_executable(&arguments.executable)?;
        let commands = Rc::new(RefCell::new(CommandSystem::editor_defaults()?));
        let configuration = crate::configuration::Configuration::load(file_system.clone());
        let preferences = crate::plugin_preferences::PluginPreferences::load(file_system.clone());
        // Validate each startup batch against earlier successful plugins. Failed
        // plugins can then roll back their effects before the live tree is built.
        let mut staging_tree = UiTree::new();
        let plugins_system = PluginsSystem::new(
            &file_system,
            arguments,
            UiNodeId(1),
            commands,
            Rc::new(RefCell::new(configuration)),
            Rc::new(RefCell::new(preferences)),
            |commands| {
                staging_tree
                    .apply_batch(commands)
                    .map_err(|error| io::Error::other(format!("Invalid plugin UI: {error}")))
            },
        )?;
        Self::with_services(
            file_system,
            plugins_system,
            Box::new(crate::platform::SystemFileDialog),
        )
    }

    pub(super) fn with_services(
        file_system: FileSystem,
        plugins_system: PluginsSystem,
        dialogs: Box<dyn crate::platform::FileDialog>,
    ) -> io::Result<Self> {
        let workspace = Workspace::new();

        let mut ui_tree = UiTree::new();
        for command in plugins_system.take_commands() {
            ui_tree.apply(command).map_err(|error| {
                io::Error::other(format!("Could not apply plugin UI command: {error}"))
            })?;
        }

        let mut app = Self {
            exit_requested: false,
            document_files: crate::document_files::DocumentFiles::new(file_system, dialogs),
            command_system: plugins_system.command_system(),
            clipboard: SystemClipboard::default(),
            workspace,
            editor_controls: EditorControls::new(),
            ui_tree,
            plugins_system,
            layout_engine: UiLayoutEngine::new(),
            renderer: UiRenderer::new(),
        };
        app.sync_ui_controls();
        Ok(app)
    }
}
