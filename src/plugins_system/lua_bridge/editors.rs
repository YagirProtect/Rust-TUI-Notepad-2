use super::{LuaBridge, ui_options};
use crate::contracts::{UiCommand, UiContent, UiNode, UiNodeId, UiSize};
use std::rc::Rc;

impl LuaBridge {
    pub(super) fn register_editor_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let commands = Rc::clone(&self.commands);
        let next_id = Rc::clone(&self.next_id);
        let current_parent = Rc::clone(&self.current_parent);
        editor.set(
            "create_editor",
            self.lua.create_function(move |_, options: mlua::Table| {
                let parent = ui_options::parent(Some(&options), current_parent.get())?;
                let mut layout = ui_options::layout(Some(&options))?;
                if !options.contains_key("height")? {
                    layout.height = UiSize::Fill;
                }
                let style_options = options.get::<Option<mlua::Table>>("style")?;
                let style = ui_options::style(style_options.as_ref())?;
                let document_id = options.get::<Option<u64>>("document_id")?;
                let generated = options.get::<Option<bool>>("generated")?.unwrap_or(false);
                if generated && document_id.is_some() {
                    return Err(mlua::Error::external(
                        "A generated editor creates its own document",
                    ));
                }
                let line_numbers = options
                    .get::<Option<bool>>("line_numbers")?
                    .unwrap_or(false);
                let z_index = ui_options::z_index(Some(&options))?;
                let id = UiNodeId(next_id.get());
                let following =
                    id.0.checked_add(1)
                        .ok_or_else(|| mlua::Error::external("Закончились идентификаторы UI"))?;
                next_id.set(following);
                commands.borrow_mut().push(UiCommand::Create {
                    parent,
                    node: UiNode {
                        z_index,
                        id,
                        layout,
                        style,
                        visible: true,
                        content: UiContent::Editor { document_id },
                    },
                });
                if generated {
                    commands
                        .borrow_mut()
                        .push(UiCommand::SetEditorGenerated { id });
                }
                if line_numbers {
                    commands
                        .borrow_mut()
                        .push(UiCommand::SetEditorLineNumbers { id, enabled: true });
                }
                Ok(id.0)
            })?,
        )?;
        let commands = Rc::clone(&self.commands);
        editor.set(
            "set_line_numbers",
            self.lua
                .create_function(move |_, (id, enabled): (u64, bool)| {
                    commands.borrow_mut().push(UiCommand::SetEditorLineNumbers {
                        id: UiNodeId(id),
                        enabled,
                    });
                    Ok(())
                })?,
        )?;
        Ok(())
    }
}
