use crate::contracts::UiNodeId;
use crate::file_system::c_file_system::FileSystem;
use crate::plugins_system::{PluginsSystem, lua_bridge::tests::support::bridge_from_script};
use std::io;
use std::path::Path;

impl PluginsSystem {
    pub(crate) fn from_test_bridge(
        bridge: crate::plugins_system::lua_bridge::LuaBridge,
        catalog: std::rc::Rc<std::cell::RefCell<crate::plugins_system::PluginCatalog>>,
    ) -> Self {
        Self { bridge, catalog }
    }
    pub(crate) fn execute_test_script(&self, source: &str) -> mlua::Result<()> {
        self.bridge.execute_script(source, "test_assertions.lua")
    }
    pub(crate) fn from_source_with_configuration(
        source: &str,
        configuration: std::rc::Rc<std::cell::RefCell<crate::configuration::Configuration>>,
        preferences: std::rc::Rc<std::cell::RefCell<crate::plugin_preferences::PluginPreferences>>,
        catalog: std::rc::Rc<std::cell::RefCell<crate::plugins_system::PluginCatalog>>,
    ) -> io::Result<Self> {
        let bridge = crate::plugins_system::lua_bridge::LuaBridge::new(
            std::rc::Rc::new(crate::application_arguments::ApplicationArguments::default()),
            UiNodeId(1),
            crate::command_system::tests::support::command_system(),
            configuration,
            preferences,
            catalog.clone(),
        )
        .map_err(|error| io::Error::other(error.to_string()))?;
        bridge
            .configure_modules(FileSystem::new(Some(std::path::PathBuf::from(env!(
                "CARGO_MANIFEST_DIR"
            ))))?)
            .map_err(|error| io::Error::other(error.to_string()))?;
        bridge
            .execute_script(source, "configured_test.lua")
            .map_err(|error| io::Error::other(error.to_string()))?;
        Ok(Self { bridge, catalog })
    }
    pub(crate) fn from_source(source: &str, name: &str) -> io::Result<Self> {
        let bridge = bridge_from_script(source, name, UiNodeId(1))
            .map_err(|error| io::Error::other(error.to_string()))?;
        let catalog = crate::plugins_system::lua_bridge::tests::support::plugin_catalog(&bridge);
        Ok(Self { bridge, catalog })
    }
    pub(crate) fn from_script(file_system: &FileSystem, path: &Path) -> io::Result<Self> {
        let source = file_system.load_text(path)?;
        Self::from_source(&source, &path.to_string_lossy())
    }
}
