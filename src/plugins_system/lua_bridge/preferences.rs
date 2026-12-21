use super::LuaBridge;
use crate::plugin_preferences::{PluginPreferences, PreferenceValue};
use std::cell::RefCell;
use std::rc::Rc;

impl LuaBridge {
    pub(super) fn register_preferences_api(
        &self,
        editor: &mlua::Table,
        preferences: Rc<RefCell<PluginPreferences>>,
    ) -> mlua::Result<()> {
        let api = self.lua.create_table()?;
        let reader = Rc::clone(&preferences);
        api.set(
            "get",
            self.lua.create_function(
                move |lua, (key, default): (String, mlua::Value)| match reader.borrow().get(&key) {
                    Some(value) => to_lua(lua, value),
                    None => Ok(default),
                },
            )?,
        )?;
        let writer = Rc::clone(&preferences);
        api.set(
            "set",
            self.lua
                .create_function(move |_, (key, value): (String, mlua::Value)| {
                    let value = from_lua(value)?;
                    writer
                        .borrow_mut()
                        .set(key, value)
                        .map_err(mlua::Error::external)
                })?,
        )?;
        let reader = Rc::clone(&preferences);
        api.set(
            "has",
            self.lua
                .create_function(move |_, key: String| Ok(reader.borrow().get(&key).is_some()))?,
        )?;
        api.set(
            "delete",
            self.lua.create_function(move |_, key: String| {
                preferences
                    .borrow_mut()
                    .delete(&key)
                    .map_err(mlua::Error::external)
            })?,
        )?;
        editor.set("prefs", api)
    }
}
pub(super) fn to_lua(lua: &mlua::Lua, value: &PreferenceValue) -> mlua::Result<mlua::Value> {
    match value {
        PreferenceValue::Bool(value) => Ok(mlua::Value::Boolean(*value)),
        PreferenceValue::Integer(value) => Ok(mlua::Value::Integer(*value)),
        PreferenceValue::Number(value) => Ok(mlua::Value::Number(*value)),
        PreferenceValue::Text(value) => Ok(mlua::Value::String(lua.create_string(value)?)),
    }
}

pub(super) fn from_lua(value: mlua::Value) -> mlua::Result<PreferenceValue> {
    match value {
        mlua::Value::Boolean(value) => Ok(PreferenceValue::Bool(value)),
        mlua::Value::Integer(value) => Ok(PreferenceValue::Integer(value)),
        mlua::Value::Number(value) => Ok(PreferenceValue::Number(value)),
        mlua::Value::String(value) => Ok(PreferenceValue::Text(value.to_str()?.to_owned())),
        _ => Err(mlua::Error::external(
            "Preference value must be a string, number or boolean",
        )),
    }
}
