use super::LuaBridge;
use super::c_lua_callback_state::LuaCallbackState;
use crate::contracts::{UiCommand, UiEvent, UiNodeId, UiPointerKind};

impl LuaBridge {
    pub(super) fn register_pointer_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let handlers = self.pointer_handlers.clone();
        let queue = self.commands.clone();
        editor.set(
            "on_pointer",
            self.lua.create_function(
                move |lua, (id, callback, options): (u64, mlua::Function, Option<mlua::Table>)| {
                    let wheel = match options {
                        Some(options) => options.get::<Option<bool>>("wheel")?.unwrap_or(false),
                        None => false,
                    };
                    let callback = lua.create_registry_value(callback)?;
                    handlers.borrow_mut().insert(UiNodeId(id), callback);
                    queue.borrow_mut().push(UiCommand::SetWheelTarget {
                        id: UiNodeId(id),
                        enabled: wheel,
                    });
                    Ok(())
                },
            )?,
        )?;
        let queue = self.commands.clone();
        editor.set(
            "move_child",
            self.lua
                .create_function(move |_, (id, index): (u64, usize)| {
                    let index = index
                        .checked_sub(1)
                        .ok_or_else(|| mlua::Error::external("Child indices start at 1"))?;
                    queue.borrow_mut().push(UiCommand::MoveChild {
                        id: UiNodeId(id),
                        index,
                    });
                    Ok(())
                })?,
        )?;
        Ok(())
    }
    pub(super) fn handle_pointer_event(&self, event: &UiEvent) -> mlua::Result<()> {
        let UiEvent::Pointer {
            id,
            kind,
            x,
            y,
            delta_x,
            delta_y,
        } = event
        else {
            return Ok(());
        };
        let callback = {
            let handlers = self.pointer_handlers.borrow();
            handlers
                .get(id)
                .map(|key| self.lua.registry_value::<mlua::Function>(key))
                .transpose()?
        };
        if let Some(callback) = callback {
            let value = self.lua.create_table()?;
            value.set(
                "kind",
                match kind {
                    UiPointerKind::DragStart => "start",
                    UiPointerKind::DragMove => "move",
                    UiPointerKind::DragEnd => "end",
                    UiPointerKind::MiddleClick => "middle_click",
                    UiPointerKind::Wheel => "wheel",
                },
            )?;
            value.set("x", *x)?;
            value.set("y", *y)?;
            value.set("delta_x", *delta_x)?;
            value.set("delta_y", *delta_y)?;
            LuaCallbackState::new(self).run(|| callback.call::<()>(value))?;
        }
        Ok(())
    }
}
