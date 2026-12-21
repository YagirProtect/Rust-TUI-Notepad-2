use std::rc::Rc;

use super::{LuaBridge, ui_options};
use crate::contracts::{UiCommand, UiContent, UiNode, UiNodeId};

impl LuaBridge {
    pub(super) fn register_text_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let queue = self.commands.clone();
        editor.set(
            "set_visible",
            self.lua
                .create_function(move |_, (id, visible): (u64, bool)| {
                    queue.borrow_mut().push(UiCommand::SetVisible {
                        id: UiNodeId(id),
                        visible,
                    });
                    Ok(())
                })?,
        )?;
        let queue = self.commands.clone();
        editor.set(
            "remove",
            self.lua.create_function(move |_, id: u64| {
                queue
                    .borrow_mut()
                    .push(UiCommand::Remove { id: UiNodeId(id) });
                Ok(())
            })?,
        )?;
        let commands_for_create = Rc::clone(&self.commands);
        let commands_for_set = Rc::clone(&self.commands);
        let next_id = Rc::clone(&self.next_id);
        let current_parent = Rc::clone(&self.current_parent);

        editor.set(
            "create_text",
            self.lua.create_function(
                move |_, (text, options): (String, Option<mlua::Table>)| {
                    let layout = ui_options::layout(options.as_ref())?;
                    let parent = ui_options::parent(options.as_ref(), current_parent.get())?;
                    let style_table = match &options {
                        Some(options) => options.get::<Option<mlua::Table>>("style")?,
                        None => None,
                    };
                    let style = ui_options::style(style_table.as_ref())?;
                    let z_index = ui_options::z_index(options.as_ref())?;
                    let wrap = match options.as_ref() {
                        Some(options) => options.get::<Option<bool>>("wrap")?.unwrap_or(false),
                        None => false,
                    };
                    let id = UiNodeId(next_id.get());
                    let following_id = id
                        .0
                        .checked_add(1)
                        .ok_or_else(|| mlua::Error::external("Закончились идентификаторы UI"))?;
                    next_id.set(following_id);

                    commands_for_create.borrow_mut().push(UiCommand::Create {
                        parent,
                        node: UiNode {
                            z_index,
                            id,
                            layout,
                            style,
                            visible: true,
                            content: UiContent::Text { text, wrap },
                        },
                    });
                    Ok(id.0)
                },
            )?,
        )?;

        editor.set(
            "set_text",
            self.lua
                .create_function(move |_, (id, text, wrap): (u64, String, Option<bool>)| {
                    commands_for_set.borrow_mut().push(UiCommand::SetContent {
                        id: UiNodeId(id),
                        content: UiContent::Text {
                            text,
                            wrap: wrap.unwrap_or(false),
                        },
                    });
                    Ok(())
                })?,
        )?;
        let commands_for_style = Rc::clone(&self.commands);
        editor.set(
            "set_style",
            self.lua
                .create_function(move |_, (id, style): (u64, mlua::Table)| {
                    let style = ui_options::style(Some(&style))?;
                    commands_for_style.borrow_mut().push(UiCommand::SetStyle {
                        id: UiNodeId(id),
                        style,
                    });
                    Ok(())
                })?,
        )?;
        let commands_for_layout = Rc::clone(&self.commands);
        let commands_for_z = Rc::clone(&self.commands);
        editor.set(
            "set_z_index",
            self.lua
                .create_function(move |_, (id, z_index): (u64, i32)| {
                    commands_for_z.borrow_mut().push(UiCommand::SetZIndex {
                        id: UiNodeId(id),
                        z_index,
                    });
                    Ok(())
                })?,
        )?;
        editor.set(
            "set_layout",
            self.lua
                .create_function(move |_, (id, layout): (u64, mlua::Table)| {
                    let layout = ui_options::layout(Some(&layout))?;
                    commands_for_layout.borrow_mut().push(UiCommand::SetLayout {
                        id: UiNodeId(id),
                        layout,
                    });
                    Ok(())
                })?,
        )?;
        Ok(())
    }
}
