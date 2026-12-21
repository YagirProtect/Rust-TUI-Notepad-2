use std::rc::Rc;

use super::c_lua_callback_state::LuaCallbackState;
use super::c_parent_scope::ParentScope;
use super::{LuaBridge, ui_options};
use crate::contracts::{UiCommand, UiContent, UiNode, UiNodeId, UiSize};

impl LuaBridge {
    pub(super) fn register_container_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        for (name, content) in [
            ("row", UiContent::Row),
            ("masked_row", UiContent::MaskedRow),
            ("column", UiContent::Column),
        ] {
            let commands = Rc::clone(&self.commands);
            let state = LuaCallbackState::new(self);
            let next_id = Rc::clone(&self.next_id);
            let current_parent = Rc::clone(&self.current_parent);

            editor.set(
                name,
                self.lua.create_function(
                    move |_, (options, body): (mlua::Table, mlua::Function)| {
                        let parent = ui_options::parent(Some(&options), current_parent.get())?;
                        let mut layout = ui_options::layout(Some(&options))?;
                        // Containers fit their children by default instead of clipping them to one line.
                        if !options.contains_key("height")? {
                            layout.height = UiSize::Auto;
                        }
                        let style_options = options.get::<Option<mlua::Table>>("style")?;
                        let style = ui_options::style(style_options.as_ref())?;
                        let z_index = ui_options::z_index(Some(&options))?;
                        let id = UiNodeId(next_id.get());
                        let following = id.0.checked_add(1).ok_or_else(|| {
                            mlua::Error::external("Закончились идентификаторы UI")
                        })?;

                        state.run(|| {
                            next_id.set(following);
                            commands.borrow_mut().push(UiCommand::Create {
                                parent,
                                node: UiNode {
                                    z_index,
                                    id,
                                    layout,
                                    style,
                                    visible: true,
                                    content: content.clone(),
                                },
                            });

                            // Release the RefCell borrow before Lua runs: the body may create nested containers.
                            let _scope = ParentScope::enter(Rc::clone(&current_parent), id);
                            body.call::<()>(id.0)?;
                            Ok(id.0)
                        })
                    },
                )?,
            )?;
        }
        Ok(())
    }
}
