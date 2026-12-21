use crate::app::App;
use crate::file_system::c_file_system::FileSystem;
use crate::plugins_system::PluginsSystem;
use std::io;
use std::path::Path;

pub(super) struct NoGraphicalDialog;
impl crate::platform::FileDialog for NoGraphicalDialog {
    fn choose_open_path(&mut self) -> crate::platform::FileDialogChoice {
        crate::platform::FileDialogChoice::Unavailable
    }
    fn choose_save_path(&mut self) -> crate::platform::FileDialogChoice {
        crate::platform::FileDialogChoice::Unavailable
    }
}

impl App {
    pub(super) fn with_plugins(
        plugins_system: PluginsSystem,
        dialogs: Box<dyn crate::platform::FileDialog>,
    ) -> io::Result<Self> {
        Self::with_services(FileSystem::new(None)?, plugins_system, dialogs)
    }

    pub(super) fn execute_queued_commands(
        &mut self,
        rectangles: &std::collections::HashMap<crate::contracts::UiNodeId, ratatui::layout::Rect>,
    ) -> bool {
        crate::command_system::execute_pending(
            &self.command_system,
            &mut crate::command_system::CommandContext {
                editors: &mut self.editor_controls,
                workspace: &mut self.workspace,
                clipboard: &mut crate::command_system::tests::support::MemoryClipboard::default(),
                rectangles,
            },
        )
    }
    pub(super) fn with_source(source: &str) -> io::Result<Self> {
        Self::with_plugins(
            PluginsSystem::from_source(source, "editor_test.lua")?,
            Box::new(NoGraphicalDialog),
        )
    }
    pub(super) fn with_script(path: &Path) -> io::Result<Self> {
        let file_system = FileSystem::new(None)?;
        let plugins_system = PluginsSystem::from_script(&file_system, path)?;
        Self::with_plugins(plugins_system, Box::new(NoGraphicalDialog))
    }
}
