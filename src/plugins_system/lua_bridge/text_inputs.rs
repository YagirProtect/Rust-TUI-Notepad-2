use super::{LuaBridge, ui_options};
use crate::contracts::{UiCommand, UiContent, UiNode, UiNodeId};

impl LuaBridge {
    pub(super) fn register_text_input_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let commands = self.commands.clone();
        let handlers = self.action_handlers.clone();
        let next = self.next_id.clone();
        let parent = self.current_parent.clone();
        editor.set(
            "create_text_input",
            self.lua.create_function(
                move |lua, (text, options, callback): (String, mlua::Table, mlua::Function)| {
                    let multiline = options.get::<Option<bool>>("multiline")?.unwrap_or(false);
                    if invalid_text(&text, multiline) {
                        return Err(mlua::Error::external("Invalid text input characters"));
                    }
                    let layout = ui_options::layout(Some(&options))?;
                    let parent = ui_options::parent(Some(&options), parent.get())?;
                    let style_options = options.get::<Option<mlua::Table>>("style")?;
                    let style = ui_options::style(style_options.as_ref())?;
                    let z_index = ui_options::z_index(Some(&options))?;
                    let id = UiNodeId(next.get());
                    let following =
                        id.0.checked_add(1)
                            .ok_or_else(|| mlua::Error::external("UI identifiers exhausted"))?;
                    let cursor = text.chars().count();
                    let callback = lua.create_registry_value(callback)?;
                    next.set(following);
                    handlers.borrow_mut().insert(id, callback);
                    commands.borrow_mut().push(UiCommand::Create {
                        parent,
                        node: UiNode {
                            id,
                            layout,
                            style,
                            z_index,
                            visible: true,
                            content: UiContent::TextInput {
                                text,
                                cursor,
                                anchor: cursor,
                            },
                        },
                    });
                    Ok(id.0)
                },
            )?,
        )?;
        let commands = self.commands.clone();
        editor.set(
            "set_text_input",
            self.lua.create_function(
                move |_,
                      (id, text, cursor, anchor, multiline): (
                    u64,
                    String,
                    usize,
                    usize,
                    Option<bool>,
                )| {
                    let length = text.chars().count();
                    if cursor > length
                        || anchor > length
                        || invalid_text(&text, multiline.unwrap_or(false))
                    {
                        return Err(mlua::Error::external("Invalid text input state"));
                    }
                    commands.borrow_mut().push(UiCommand::SetContent {
                        id: UiNodeId(id),
                        content: UiContent::TextInput {
                            text,
                            cursor,
                            anchor,
                        },
                    });
                    Ok(())
                },
            )?,
        )?;
        editor.set(
            "word_range",
            self.lua
                .create_function(|_, (text, position): (String, usize)| {
                    let range = crate::text::word_range(&text, position);
                    Ok((range.start, range.end))
                })?,
        )?;
        self.lua
            .load(include_str!("../../../lua/ui/text_input.lua"))
            .set_name("editor.text_input")
            .call::<()>(editor.clone())
    }
}

fn invalid_text(text: &str, multiline: bool) -> bool {
    text.chars()
        .any(|c| c.is_control() && !(multiline && matches!(c, '\n' | '\t')))
}
