//! Load catalog entries in configured order, recording failures without stopping later plugins.

use super::lua_bridge::LuaBridge;
use super::{PluginCatalog, PluginsSystem};
use crate::command_system::CommandSystem;
use crate::contracts::UiNodeId;
use crate::file_system::c_file_system::FileSystem;
use std::cell::RefCell;
use std::io;
use std::rc::Rc;

impl PluginsSystem {
    pub(crate) fn new(
        file_system: &FileSystem,
        arguments: Rc<crate::application_arguments::ApplicationArguments>,
        first_id: UiNodeId,
        commands: Rc<RefCell<CommandSystem>>,
        configuration: Rc<RefCell<crate::configuration::Configuration>>,
        preferences: Rc<RefCell<crate::plugin_preferences::PluginPreferences>>,
        mut validate_ui: impl FnMut(&[crate::contracts::UiCommand]) -> io::Result<()>,
    ) -> io::Result<Self> {
        let catalog = Rc::new(RefCell::new(PluginCatalog::load(file_system.clone())?));
        let bridge = LuaBridge::new(
            arguments,
            first_id,
            commands,
            configuration,
            preferences,
            Rc::clone(&catalog),
        )
        .map_err(|error| io::Error::other(error.to_string()))?;
        let candidates = catalog.borrow().load_candidates();
        bridge
            .configure_modules(file_system.clone())
            .map_err(|error| io::Error::other(error.to_string()))?;
        for (folder, path) in candidates {
            let result = file_system
                .load_text(&path)
                .map_err(|error| {
                    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
                })
                .and_then(|source| {
                    bridge
                        .execute_plugin(&source, &path.to_string_lossy(), &mut validate_ui)
                        .map_err(|error| {
                            io::Error::other(format!("Plugin {}: {error}", path.display()))
                        })
                });
            let error = result.err().map(|error| error.to_string());
            if let Some(error) = &error {
                let _ = yaglog::Logger::log_error_with("Plugin loading", error);
            }
            catalog.borrow_mut().record_load_result(&folder, error);
        }
        Ok(Self { bridge, catalog })
    }
}
