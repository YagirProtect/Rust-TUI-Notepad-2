use std::rc::Rc;

use super::LuaBridge;
use super::c_lua_callback_state::LuaCallbackState;
use crate::command_system::{CommandHandler, CommandScope};

impl LuaBridge {
    pub(super) fn register_command_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let registry = Rc::downgrade(&self.command_system);
        let state = LuaCallbackState::new(self);
        editor.set(
            "register_command",
            self.lua
                .create_function(move |lua, (name, callback): (String, mlua::Function)| {
                    let registry = registry
                        .upgrade()
                        .ok_or_else(|| mlua::Error::external("Command system is unavailable"))?;
                    let callback = lua.create_registry_value(callback)?;
                    // The registry does not retain the interpreter or introduce an ownership cycle.
                    let lua = lua.weak();
                    let state = state.clone();
                    let handler: CommandHandler = Rc::new(move |_| {
                        let lua = lua
                            .try_upgrade()
                            .ok_or_else(|| std::io::Error::other("Lua runtime has stopped"))?;
                        let callback = lua
                            .registry_value::<mlua::Function>(&callback)
                            .map_err(|error| std::io::Error::other(error.to_string()))?;
                        state
                            .call(callback)
                            .map_err(|error| std::io::Error::other(error.to_string()))?;
                        Ok(true)
                    });
                    let result = registry.borrow_mut().register(name, handler);
                    result.map_err(mlua::Error::external)
                })?,
        )?;

        let registry = Rc::downgrade(&self.command_system);
        editor.set(
            "bind_key",
            self.lua.create_function(
                move |_, (key, command, options): (String, String, Option<mlua::Table>)| {
                    let context = options
                        .as_ref()
                        .map(|o| o.get::<Option<String>>("context"))
                        .transpose()?
                        .flatten()
                        .unwrap_or_else(|| "global".to_owned());
                    let replace = options
                        .as_ref()
                        .map(|o| o.get::<Option<bool>>("replace"))
                        .transpose()?
                        .flatten()
                        .unwrap_or(false);
                    let repeat = options
                        .as_ref()
                        .map(|o| o.get::<Option<bool>>("allow_repeat"))
                        .transpose()?
                        .flatten()
                        .unwrap_or(false);
                    let registry = registry
                        .upgrade()
                        .ok_or_else(|| mlua::Error::external("Command system is unavailable"))?;
                    let chord = key.parse().map_err(mlua::Error::external)?;
                    let scope = CommandScope::parse(&context).map_err(mlua::Error::external)?;
                    let result = registry
                        .borrow_mut()
                        .bind(chord, command, scope, replace, repeat);
                    result.map_err(mlua::Error::external)
                },
            )?,
        )?;

        let registry = Rc::downgrade(&self.command_system);
        editor.set(
            "unbind_key",
            self.lua.create_function(move |_, id: u64| {
                let registry = registry
                    .upgrade()
                    .ok_or_else(|| mlua::Error::external("Command system is unavailable"))?;
                let removed = registry.borrow_mut().unbind(id);
                Ok(removed)
            })?,
        )?;

        let registry = Rc::downgrade(&self.command_system);
        editor.set(
            "unregister_command",
            self.lua.create_function(move |_, name: String| {
                let registry = registry
                    .upgrade()
                    .ok_or_else(|| mlua::Error::external("Command system is unavailable"))?;
                let removed = registry.borrow_mut().unregister(&name);
                Ok(removed)
            })?,
        )?;

        let registry = Rc::downgrade(&self.command_system);
        editor.set(
            "run_command",
            self.lua.create_function(move |_, name: String| {
                let registry = registry
                    .upgrade()
                    .ok_or_else(|| mlua::Error::external("Command system is unavailable"))?;
                let result = registry.borrow_mut().enqueue(name);
                result.map_err(mlua::Error::external)
            })?,
        )?;
        Ok(())
    }
}
