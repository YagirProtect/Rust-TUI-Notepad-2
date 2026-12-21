//! Plugin discovery, ordered loading, shared runtime, and failure isolation.

mod c_plugin;
mod c_plugin_catalog;
mod c_plugin_setting;
mod settings;
pub(crate) use c_plugin_catalog::PluginCatalog;
mod c_plugin_config;
mod c_plugin_data;
mod c_plugins_init;
mod c_plugins_system;
mod loading;
pub(crate) mod lua_bridge;

pub use c_plugin::Plugin;
pub use c_plugin_data::PluginData;
pub use c_plugins_system::PluginsSystem;

#[cfg(test)]
mod tests;
