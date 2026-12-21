use super::LuaBridge;
use super::c_layout_subscription::LayoutSubscription;
use super::c_lua_callback_state::LuaCallbackState;
use crate::contracts::{UiLayoutSnapshot, UiNodeId};

impl LuaBridge {
    pub(super) fn register_layout_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let handlers = self.layout_handlers.clone();
        editor.set(
            "on_layout",
            self.lua
                .create_function(move |lua, (id, callback): (u64, mlua::Function)| {
                    let callback = lua.create_registry_value(callback)?;
                    handlers.borrow_mut().insert(
                        UiNodeId(id),
                        LayoutSubscription {
                            callback,
                            last: None,
                        },
                    );
                    Ok(())
                })?,
        )?;
        editor.set(
            "text_width",
            self.lua.create_function(|_, text: String| {
                Ok(unicode_width::UnicodeWidthStr::width(text.as_str()))
            })?,
        )?;
        editor.set(
            "text_height",
            self.lua
                .create_function(|_, (text, width): (String, u16)| {
                    Ok(ratatui::widgets::Paragraph::new(text)
                        .wrap(ratatui::widgets::Wrap { trim: false })
                        .line_count(width))
                })?,
        )?;
        Ok(())
    }
    pub(crate) fn layout_views(&self) -> Vec<UiNodeId> {
        self.layout_handlers.borrow().keys().copied().collect()
    }
    pub(crate) fn publish_layout(
        &self,
        id: UiNodeId,
        layout: UiLayoutSnapshot,
    ) -> mlua::Result<()> {
        let callback = {
            let mut handlers = self.layout_handlers.borrow_mut();
            let Some(handler) = handlers.get_mut(&id) else {
                return Ok(());
            };
            if handler.last == Some(layout) {
                return Ok(());
            }
            let callback = self
                .lua
                .registry_value::<mlua::Function>(&handler.callback)?;
            handler.last = Some(layout);
            callback
        };
        let value = self.lua.create_table()?;
        for (name, number) in [
            ("x", layout.x),
            ("y", layout.y),
            ("width", layout.width),
            ("height", layout.height),
            ("viewport_x", layout.viewport_x),
            ("viewport_y", layout.viewport_y),
            ("viewport_width", layout.viewport_width),
            ("viewport_height", layout.viewport_height),
        ] {
            value.set(name, number)?;
        }
        LuaCallbackState::new(self).run(|| callback.call::<()>(value))
    }
}
