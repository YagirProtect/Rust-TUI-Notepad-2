use super::{LuaBridge, ui_options};
use crate::contracts::{UiCommand, UiContent, UiNode, UiNodeId};
use std::rc::Rc;

impl LuaBridge {
    pub(super) fn register_button_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let commands = Rc::clone(&self.commands);
        let handlers = Rc::clone(&self.action_handlers);
        let next_id = Rc::clone(&self.next_id);
        let current_parent = Rc::clone(&self.current_parent);
        editor.set(
            "create_button",
            self.lua.create_function(
                move |lua, (options, callback): (mlua::Table, mlua::Function)| {
                    let layout = ui_options::layout(Some(&options))?;
                    let parent = ui_options::parent(Some(&options), current_parent.get())?;
                    let style_options = options.get::<Option<mlua::Table>>("style")?;
                    let style = ui_options::style(style_options.as_ref())?;
                    let z_index = ui_options::z_index(Some(&options))?;
                    let draggable = options.get::<Option<bool>>("draggable")?.unwrap_or(false);
                    let id = UiNodeId(next_id.get());
                    let following = id
                        .0
                        .checked_add(1)
                        .ok_or_else(|| mlua::Error::external("Закончились идентификаторы UI"))?;
                    let callback = lua.create_registry_value(callback)?;
                    next_id.set(following);
                    handlers.borrow_mut().insert(id, callback);
                    commands.borrow_mut().push(UiCommand::Create {
                        parent,
                        node: UiNode {
                            z_index,
                            id,
                            layout,
                            style,
                            visible: true,
                            content: if draggable {
                                UiContent::DragButton {
                                    action: "click".into(),
                                }
                            } else {
                                UiContent::Button {
                                    action: "click".into(),
                                }
                            },
                        },
                    });
                    Ok(id.0)
                },
            )?,
        )?;
        Ok(())
    }
}
