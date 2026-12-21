use super::LuaBridge;
use super::preferences::{from_lua, to_lua};
use crate::plugin_preferences::{PluginPreferences, PreferenceValue};
use crate::plugins_system::PluginCatalog;
use std::cell::RefCell;
use std::rc::Rc;

impl LuaBridge {
    pub(super) fn register_plugins_api(
        &self,
        editor: &mlua::Table,
        catalog: Rc<RefCell<PluginCatalog>>,
        preferences: Rc<RefCell<PluginPreferences>>,
    ) -> mlua::Result<()> {
        let api = self.lua.create_table()?;
        let reader = Rc::clone(&catalog);
        api.set(
            "list",
            self.lua.create_function(move |lua, ()| {
                let result = lua.create_table()?;
                let catalog = reader.borrow();
                let restart_required = catalog.restart_required();
                for (index, plugin) in catalog.plugins().iter().enumerate() {
                    let item = lua.create_table()?;
                    item.set("folder", plugin.folder.as_str())?;
                    item.set("name", plugin.data.name.as_str())?;
                    item.set("version", plugin.data.version.as_str())?;
                    item.set(
                        "description",
                        plugin
                            .data
                            .description
                            .chars()
                            .take(255)
                            .collect::<String>(),
                    )?;
                    item.set("enabled", plugin.enabled)?;
                    item.set("loaded", plugin.loaded)?;
                    item.set("error", plugin.load_error.as_deref())?;
                    item.set("restart_required", restart_required)?;
                    item.set("order", index + 1)?;
                    result.set(index + 1, item)?;
                }
                Ok(result)
            })?,
        )?;
        let writer = Rc::clone(&catalog);
        api.set(
            "move",
            self.lua
                .create_function(move |_, (folder, index): (String, usize)| {
                    let index = index
                        .checked_sub(1)
                        .ok_or_else(|| mlua::Error::external("Plugin indices start at 1"))?;
                    writer
                        .borrow_mut()
                        .move_plugin(&folder, index)
                        .map_err(mlua::Error::external)
                })?,
        )?;
        let writer = Rc::clone(&catalog);
        api.set(
            "set_enabled",
            self.lua
                .create_function(move |_, (folder, enabled): (String, mlua::Value)| {
                    let mlua::Value::Boolean(enabled) = enabled else {
                        return Err(mlua::Error::external("Plugin enabled must be a boolean"));
                    };
                    writer
                        .borrow_mut()
                        .set_enabled(&folder, enabled)
                        .map_err(mlua::Error::external)
                })?,
        )?;
        let reader = Rc::clone(&catalog);
        let values = Rc::clone(&preferences);
        api.set(
            "settings",
            self.lua.create_function(
                move |lua, (folder, include_defaults): (String, Option<bool>)| {
                    let catalog = reader.borrow();
                    let preferences = values.borrow();
                    let settings = if include_defaults.unwrap_or(false) {
                        catalog.settings_with_defaults(&folder, &preferences)
                    } else {
                        catalog.settings(&folder, &preferences)
                    }
                    .map_err(mlua::Error::external)?;
                    let result = lua.create_table()?;
                    for (index, setting) in settings.into_iter().enumerate() {
                        let item = lua.create_table()?;
                        item.set("key", setting.key)?;
                        item.set(
                            "kind",
                            match &setting.value {
                                PreferenceValue::Bool(_) => "boolean",
                                PreferenceValue::Integer(_) => "integer",
                                PreferenceValue::Number(_) => "number",
                                PreferenceValue::Text(_) => "string",
                            },
                        )?;
                        item.set("value", to_lua(lua, &setting.value)?)?;
                        if let Some(default) = setting.default {
                            item.set("default", to_lua(lua, &default)?)?;
                        }
                        result.set(index + 1, item)?;
                    }
                    Ok(result)
                },
            )?,
        )?;
        let writer = Rc::clone(&catalog);
        let values = Rc::clone(&preferences);
        api.set(
            "set_setting",
            self.lua.create_function(
                move |_, (folder, key, value): (String, String, mlua::Value)| {
                    writer
                        .borrow()
                        .set_setting(&folder, &key, from_lua(value)?, &mut values.borrow_mut())
                        .map_err(mlua::Error::external)
                },
            )?,
        )?;
        api.set(
            "reset_setting",
            self.lua
                .create_function(move |_, (folder, key): (String, String)| {
                    catalog
                        .borrow()
                        .reset_setting(&folder, &key, &mut preferences.borrow_mut())
                        .map_err(mlua::Error::external)
                })?,
        )?;
        editor.set("plugins", api)?;
        let exports = self.lua.create_table()?;
        self.lua
            .set_named_registry_value("notepad.plugin_exports", exports.clone())?;
        let settings = self.lua.create_table()?;
        self.lua
            .set_named_registry_value("notepad.plugin_settings", settings.clone())?;
        self.lua
            .load(include_str!("../../../lua/plugin_exports.lua"))
            .set_name("editor.plugins.exports")
            .call::<()>((editor.clone(), exports))?;
        self.lua
            .load(include_str!("../../../lua/ui/plugin_settings.lua"))
            .set_name("editor.plugin_settings")
            .call::<()>((editor.clone(), settings))?;
        self.lua
            .load(include_str!("../../../lua/ui/plugin_list.lua"))
            .set_name("editor.plugin_list")
            .call::<()>(editor.clone())
    }
}
