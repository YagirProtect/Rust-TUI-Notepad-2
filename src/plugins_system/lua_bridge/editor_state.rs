use super::LuaBridge;
use super::c_editor_state_subscription::EditorStateSubscription;
use super::c_lua_callback_state::LuaCallbackState;
use super::c_published_editor_state::PublishedEditorState;
use crate::contracts::UiNodeId;
use crate::document_files::DocumentStatus;
use crate::editor_controls::EditorState;

impl LuaBridge {
    pub(super) fn register_editor_state_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let handlers = self.editor_state_handlers.clone();
        editor.set(
            "on_editor_state",
            self.lua.create_function(
                move |lua, (owner, callback): (u64, Option<mlua::Function>)| {
                    let owner = UiNodeId(owner);
                    match callback {
                        Some(callback) => {
                            let callback = lua.create_registry_value(callback)?;
                            handlers.borrow_mut().insert(
                                owner,
                                EditorStateSubscription {
                                    callback,
                                    last: None,
                                },
                            );
                        }
                        None => {
                            handlers.borrow_mut().remove(&owner);
                        }
                    }
                    Ok(())
                },
            )?,
        )
    }

    pub(crate) fn has_editor_state_subscribers(&self) -> bool {
        !self.editor_state_handlers.borrow().is_empty()
    }

    pub(crate) fn publish_editor_state(
        &self,
        state: Option<EditorState>,
        document: Option<DocumentStatus>,
    ) -> mlua::Result<()> {
        let current = PublishedEditorState {
            editor: state,
            document,
        };
        // Do not hold a RefCell borrow while invoking a user callback.
        let owners: Vec<_> = self
            .editor_state_handlers
            .borrow()
            .keys()
            .copied()
            .collect();
        for owner in owners {
            let callback = {
                let mut handlers = self.editor_state_handlers.borrow_mut();
                let Some(handler) = handlers.get_mut(&owner) else {
                    continue;
                };
                if handler.last.as_ref() == Some(&current) {
                    continue;
                }
                let callback: mlua::Function = self.lua.registry_value(&handler.callback)?;
                handler.last = Some(current.clone());
                callback
            };
            let table = current
                .editor
                .as_ref()
                .map(|state| {
                    let table = self.lua.create_table()?;
                    table.set("view", state.view.0)?;
                    table.set("document_id", state.document_id)?;
                    table.set("version", state.version)?;
                    // Lua exposes user-facing line and column numbers starting at one.
                    table.set("line", state.line + 1)?;
                    table.set("column", state.column + 1)?;
                    table.set("position", state.position)?;
                    table.set("anchor", state.anchor)?;
                    table.set("selected_characters", state.selected_characters)?;
                    table.set("characters", state.characters)?;
                    table.set("lines", state.lines)?;
                    table.set("read_only", state.read_only)?;
                    if let Some(document) = &current.document {
                        table.set("path", document.path.clone())?;
                        table.set("dirty", document.dirty)?;
                    }
                    Ok::<_, mlua::Error>(table)
                })
                .transpose()?;
            if let Err(error) = LuaCallbackState::new(self).run(|| callback.call::<()>(table)) {
                // One plugin's error must not prevent delivery to other subscribers.
                let _ = yaglog::Logger::log_error_with("Editor state callback", error);
            }
        }
        Ok(())
    }
}
