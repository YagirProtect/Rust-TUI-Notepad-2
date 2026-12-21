use std::rc::Rc;

use super::LuaBridge;
use super::c_lua_callback_state::LuaCallbackState;
use crate::contracts::{UiCommand, UiNodeId};

impl LuaBridge {
    pub(super) fn register_window_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let commands = Rc::clone(&self.commands);
        let state = LuaCallbackState::new(self);
        // Compose windows in Lua from the same controls exposed to plugins.
        // Rust provides the error boundary when delivering the result.
        let complete = self.lua.create_function(
            move |_, (id, callback, result): (u64, mlua::Function, mlua::Value)| {
                commands
                    .borrow_mut()
                    .push(UiCommand::CloseDialog { id: UiNodeId(id) });
                // Closure is already queued. If the user's callback fails, roll back
                // its UI changes without keeping the window open.
                if let Err(error) = state.run(|| callback.call::<()>(result)) {
                    let _ = yaglog::Logger::log_error_with("Lua dialog callback", error);
                }
                Ok(())
            },
        )?;
        self.lua
            .load(include_str!("../../../lua/ui/window.lua"))
            .set_name("editor.window")
            .call::<()>((editor.clone(), complete.clone()))?;
        self.lua
            .load(include_str!("../../../lua/ui/message_box.lua"))
            .set_name("editor.message_box")
            .call::<()>((editor.clone(), complete))
    }
}
