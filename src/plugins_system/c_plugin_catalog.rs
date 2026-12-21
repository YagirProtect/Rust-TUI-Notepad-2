use super::c_plugin_config::PluginConfig;
use super::c_plugins_init::PluginsInit;
use super::{Plugin, PluginData};
use crate::file_system::c_file_system::FileSystem;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

// Metadata and load order only. The catalog neither executes Lua nor manages UI.
pub(crate) struct PluginCatalog {
    file_system: FileSystem,
    plugins: Vec<Plugin>,
    init: PluginsInit,
    startup_order: Vec<String>,
}

impl PluginCatalog {
    pub(crate) fn load(file_system: FileSystem) -> io::Result<Self> {
        let root = file_system.plugins_path();
        let mut plugins = Vec::new();
        for directory in file_system.directories(&root)? {
            let folder = directory
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| invalid("Plugin folder name is not valid UTF-8"))?
                .to_owned();
            let path = directory.join("data.json");
            let metadata = read_json::<PluginData>(&file_system, &path).and_then(|data| {
                if data.name.trim().is_empty() || data.version.trim().is_empty() {
                    return Err(invalid(format!(
                        "{}: name and version must not be empty",
                        path.display()
                    )));
                }
                Ok(data)
            });
            let (data, load_error) = match metadata {
                Ok(data) => (data, None),
                Err(error) => {
                    let error = error.to_string();
                    let _ = yaglog::Logger::log_error_with("Plugin metadata", &error);
                    (
                        PluginData {
                            name: folder.clone(),
                            version: "unknown".into(),
                            description: "Plugin metadata could not be loaded.".into(),
                            settings: Default::default(),
                        },
                        Some(error),
                    )
                }
            };
            plugins.push(Plugin {
                folder,
                data,
                enabled: false,
                loaded: false,
                load_error,
            });
        }
        let path = root.join("init.json");
        let defaults = PluginsInit {
            plugins: plugins
                .iter()
                .filter(|plugin| plugin.folder == "default" && plugin.load_error.is_none())
                .map(|plugin| PluginConfig {
                    folder: plugin.folder.clone(),
                    enabled: true,
                })
                .collect(),
        };
        let mut init = file_system.load_json_or_default(&path, defaults);
        // Missing folders must not enter script paths or startup-order comparisons.
        // Normalize the runtime catalog without rewriting the user's configuration on load.
        init.plugins.retain(|entry| {
            if let Some(plugin) = plugins
                .iter_mut()
                .find(|plugin| plugin.folder == entry.folder)
            {
                plugin.enabled = entry.enabled;
                true
            } else {
                let _ = yaglog::Logger::log_warn(format_args!(
                    "Ignoring missing plugin '{}' listed in {}",
                    entry.folder,
                    path.display()
                ));
                false
            }
        });
        let startup_order = init
            .plugins
            .iter()
            .filter(|entry| entry.enabled)
            .map(|entry| entry.folder.clone())
            .collect();
        let mut catalog = Self {
            file_system,
            plugins,
            init,
            startup_order,
        };
        catalog.sort_by_load_order();
        Ok(catalog)
    }

    pub(crate) fn plugins(&self) -> &[Plugin] {
        &self.plugins
    }

    pub(crate) fn restart_required(&self) -> bool {
        self.plugins
            .iter()
            .filter(|plugin| plugin.enabled)
            .map(|plugin| plugin.folder.as_str())
            .ne(self.startup_order.iter().map(String::as_str))
    }

    pub(crate) fn move_plugin(&mut self, folder: &str, index: usize) -> io::Result<bool> {
        let previous = self
            .plugins
            .iter()
            .position(|plugin| plugin.folder == folder)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("Unknown plugin '{folder}'"),
                )
            })?;
        if index >= self.plugins.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Plugin index is out of range",
            ));
        }
        if previous == index {
            return Ok(false);
        }

        let mut plugins = self.plugins.clone();
        let plugin = plugins.remove(previous);
        plugins.insert(index, plugin);
        let init = PluginsInit {
            plugins: plugins
                .iter()
                .map(|plugin| PluginConfig {
                    folder: plugin.folder.clone(),
                    enabled: plugin.enabled,
                })
                .collect(),
        };
        self.file_system
            .save_json(&self.file_system.plugins_path().join("init.json"), &init)?;
        self.plugins = plugins;
        self.init = init;
        Ok(true)
    }

    fn sort_by_load_order(&mut self) {
        let positions: HashMap<_, _> = self
            .init
            .plugins
            .iter()
            .enumerate()
            .map(|(index, entry)| (entry.folder.as_str(), index))
            .collect();
        // Append unlisted folders in discovery order.
        self.plugins.sort_by_key(|plugin| {
            positions
                .get(plugin.folder.as_str())
                .copied()
                .unwrap_or(usize::MAX)
        });
    }

    pub(super) fn plugin(&self, folder: &str) -> io::Result<&Plugin> {
        self.plugins
            .iter()
            .find(|plugin| plugin.folder == folder)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("Unknown plugin '{folder}'"),
                )
            })
    }

    pub(super) fn load_candidates(&self) -> Vec<(String, PathBuf)> {
        self.plugins
            .iter()
            .filter(|plugin| plugin.enabled && plugin.load_error.is_none())
            .map(|plugin| {
                (
                    plugin.folder.clone(),
                    self.file_system
                        .plugins_path()
                        .join(&plugin.folder)
                        .join("plugin.lua"),
                )
            })
            .collect()
    }

    pub(super) fn record_load_result(&mut self, folder: &str, error: Option<String>) {
        if let Some(plugin) = self
            .plugins
            .iter_mut()
            .find(|plugin| plugin.folder == folder)
        {
            plugin.loaded = error.is_none();
            plugin.load_error = error;
        }
    }

    pub(crate) fn set_enabled(&mut self, folder: &str, enabled: bool) -> io::Result<bool> {
        let plugin = self.plugin(folder)?;
        if plugin.enabled == enabled {
            return Ok(self.restart_required());
        }
        let mut init = self.init.clone();
        if let Some(entry) = init.plugins.iter_mut().find(|entry| entry.folder == folder) {
            entry.enabled = enabled;
        } else {
            // Persist the visible order while keeping other unlisted folders disabled.
            init.plugins = self
                .plugins
                .iter()
                .map(|plugin| PluginConfig {
                    folder: plugin.folder.clone(),
                    enabled: if plugin.folder == folder {
                        enabled
                    } else {
                        plugin.enabled
                    },
                })
                .collect();
        }
        self.file_system
            .save_json(&self.file_system.plugins_path().join("init.json"), &init)?;
        self.init = init;
        if let Some(plugin) = self
            .plugins
            .iter_mut()
            .find(|plugin| plugin.folder == folder)
        {
            plugin.enabled = enabled;
        }
        self.sort_by_load_order();
        Ok(self.restart_required())
    }
}

fn read_json<T: DeserializeOwned>(file_system: &FileSystem, path: &Path) -> io::Result<T> {
    let source = file_system
        .load_text(path)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))?;
    serde_json::from_str(source.strip_prefix('\u{feff}').unwrap_or(&source))
        .map_err(|error| invalid(format!("{}: {error}", path.display())))
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}
