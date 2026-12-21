use super::LuaBridge;
use crate::contracts::UiEvent;

impl LuaBridge {
    pub(crate) fn handle_ui_event(&self, event: &UiEvent) -> mlua::Result<()> {
        if let UiEvent::InputFocusChanged {
            previous,
            current,
            column,
        } = event
        {
            if let Some(id) = previous
                && let Err(error) = self.handle_ui_event(&UiEvent::InputKey {
                    id: *id,
                    key: "blur".into(),
                    text: None,
                })
            {
                let _ = yaglog::Logger::log_error_with("Text input blur", error);
            }
            if let Some(id) = current {
                return self.handle_ui_event(&UiEvent::InputKey {
                    id: *id,
                    key: "focus".into(),
                    text: column.map(|value| value.to_string()),
                });
            }
            return Ok(());
        }
        if matches!(event, UiEvent::Pointer { .. }) {
            return self.handle_pointer_event(event);
        }
        if let UiEvent::InputKey { id, key, text } = event {
            let callback = {
                let handlers = self.action_handlers.borrow();
                handlers
                    .get(id)
                    .map(|key| self.lua.registry_value::<mlua::Function>(key))
                    .transpose()?
            };
            if let Some(callback) = callback {
                return super::c_lua_callback_state::LuaCallbackState::new(self)
                    .run(|| callback.call::<()>((key.clone(), text.clone())));
            }
            return Ok(());
        }
        let UiEvent::ActionInvoked { id, action } = event else {
            return Ok(());
        };
        if action != "click" && action != "cancel" {
            return Ok(());
        }
        let callback = {
            let handlers = self.action_handlers.borrow();
            handlers
                .get(id)
                .map(|key| self.lua.registry_value::<mlua::Function>(key))
                .transpose()?
        };
        if let Some(callback) = callback {
            self.call_callback(callback)?;
        }
        Ok(())
    }

    pub(super) fn call_callback(&self, callback: mlua::Function) -> mlua::Result<()> {
        super::c_lua_callback_state::LuaCallbackState::new(self).call(callback)
    }
}
