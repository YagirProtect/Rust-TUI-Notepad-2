use super::LuaBridge;
use super::c_lua_callback_state::LuaCallbackState;
use crate::contracts::{EditorInput, EditorInputChange, EditorInputKind, TextEdit, UiNodeId};

impl LuaBridge {
    pub(super) fn register_editor_input_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let handlers = self.input_handlers.clone();
        editor.set(
            "on_editor_input",
            self.lua.create_function(
                move |lua, (owner, callback): (u64, Option<mlua::Function>)| {
                    if let Some(callback) = callback {
                        let callback = lua.create_registry_value(callback)?;
                        handlers.borrow_mut().insert(UiNodeId(owner), callback);
                    } else {
                        handlers.borrow_mut().remove(&UiNodeId(owner));
                    }
                    Ok(())
                },
            )?,
        )
    }

    pub(crate) fn has_input_handlers(&self) -> bool {
        !self.input_handlers.borrow().is_empty()
    }

    pub(crate) fn transform_editor_input(&self, input: &EditorInput) -> Option<EditorInputChange> {
        let mut owners: Vec<_> = self.input_handlers.borrow().keys().copied().collect();
        owners.sort_by_key(|id| id.0);
        for owner in owners {
            let result = LuaCallbackState::new(self).run(|| {
                let callback = {
                    let handlers = self.input_handlers.borrow();
                    let Some(key) = handlers.get(&owner) else {
                        return Ok(None);
                    };
                    self.lua.registry_value::<mlua::Function>(key)?
                };
                let context = self.lua.create_table()?;
                context.set("view", input.view.0)?;
                context.set("document_id", input.document_id)?;
                context.set("version", input.version)?;
                let (kind, text) = match input.kind {
                    EditorInputKind::Text(char) => ("text", Some(char.to_string())),
                    EditorInputKind::Enter => ("enter", None),
                    EditorInputKind::Backspace => ("backspace", None),
                };
                context.set("kind", kind)?;
                context.set("text", text)?;
                context.set("anchor", input.anchor)?;
                context.set("head", input.head)?;
                context.set("selection_start", input.selection_start)?;
                context.set("selection_end", input.selection_end)?;
                context.set("line_before", input.line_before.as_str())?;
                context.set("line_after", input.line_after.as_str())?;
                let Some(value) = callback.call::<Option<mlua::Table>>(context)? else {
                    return Ok(None);
                };
                let mut edits = Vec::new();
                if let Some(values) = value.get::<Option<mlua::Table>>("edits")? {
                    for value in values.sequence_values::<mlua::Table>() {
                        let value = value?;
                        edits.push(TextEdit {
                            range: value.get("start")?..value.get("end")?,
                            text: value.get("text")?,
                        });
                    }
                }
                Ok(Some(EditorInputChange {
                    edits,
                    anchor: value.get("anchor")?,
                    head: value.get("head")?,
                }))
            });
            match result {
                Ok(Some(change)) => return Some(change),
                Ok(None) => {}
                Err(error) => {
                    let _ = yaglog::Logger::log_error_with("Editor input callback", error);
                }
            }
        }
        None
    }
}
