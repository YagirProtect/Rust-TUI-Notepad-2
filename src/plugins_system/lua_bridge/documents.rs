use super::LuaBridge;
use super::c_lua_callback_state::LuaCallbackState;
use crate::contracts::UiNodeId;
use crate::document_files::{DocumentOperation, DocumentRequest, DocumentStatus};

impl LuaBridge {
    pub(crate) fn request_exit(&self) -> mlua::Result<()> {
        let editor: mlua::Table = self.lua.globals().get("editor")?;
        self.call_callback(editor.get("request_exit")?)
    }
    pub(super) fn register_document_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let handlers = self.document_state_handlers.clone();
        editor.set(
            "on_document_state",
            self.lua
                .create_function(move |lua, (view, callback): (u64, mlua::Function)| {
                    let key = lua.create_registry_value(callback)?;
                    handlers.borrow_mut().insert(
                        UiNodeId(view),
                        super::c_document_state_subscription::DocumentStateSubscription {
                            callback: key,
                            last: None,
                        },
                    );
                    Ok(())
                })?,
        )?;
        let requests = self.document_requests.clone();
        let callbacks = self.document_callbacks.clone();
        let next = self.next_id.clone();
        editor.set(
            "document_request",
            self.lua.create_function(
                move |lua, (editor, options, callback): (u64, mlua::Table, mlua::Function)| {
                    let action = options.get::<String>("action")?;
                    let operation = match action.as_str() {
                        "inspect_exit" => DocumentOperation::InspectExit,
                        "exit" => {
                            let tables = options.get::<Vec<mlua::Table>>("documents")?;
                            let mut documents = Vec::new();
                            for doc in tables {
                                documents.push((doc.get("document_id")?, doc.get("version")?));
                            }
                            DocumentOperation::Exit { documents }
                        }
                        "save_for_exit" => DocumentOperation::SaveForExit {
                            document_id: options.get("document_id")?,
                            version: options.get("version")?,
                            path: options.get("path")?,
                        },
                        "inspect" => DocumentOperation::Inspect,
                        "close" => DocumentOperation::Close {
                            document_id: options.get("document_id")?,
                            version: options.get("version")?,
                            save: options.get("save")?,
                            path: options.get("path")?,
                        },
                        "save" | "save_as" => DocumentOperation::Save {
                            document_id: options.get("document_id")?,
                            version: options.get("version")?,
                            save_as: action == "save_as",
                            path: options.get("path")?,
                        },
                        "open" => DocumentOperation::Open {
                            document_id: options.get("document_id")?,
                            version: options.get("version")?,
                            save: options.get("save")?,
                            path: options.get("path")?,
                            open_path: options.get("open_path")?,
                        },
                        "new" => DocumentOperation::New {
                            document_id: options.get("document_id")?,
                            version: options.get("version")?,
                            save: options.get("save")?,
                            path: options.get("path")?,
                        },
                        _ => return Err(mlua::Error::external("Unknown document operation")),
                    };
                    let token = next.get();
                    let following = token
                        .checked_add(1)
                        .ok_or_else(|| mlua::Error::external("Identifiers exhausted"))?;
                    let key = lua.create_registry_value(callback)?;
                    next.set(following);
                    callbacks.borrow_mut().insert(token, key);
                    requests.borrow_mut().push(DocumentRequest {
                        token,
                        editor: UiNodeId(editor),
                        operation,
                    });
                    Ok(())
                },
            )?,
        )?;
        self.lua
            .load(include_str!("../../../lua/ui/input_box.lua"))
            .set_name("editor.input_box")
            .call::<()>(editor.clone())?;
        self.lua
            .load(include_str!("../../../lua/ui/document_workflow.lua"))
            .set_name("editor.document_workflow")
            .call::<()>(editor.clone())?;
        self.lua
            .load(include_str!("../../../lua/ui/document_tabs.lua"))
            .set_name("editor.document_tabs")
            .call::<()>(editor.clone())
    }

    pub(crate) fn take_document_requests(&self) -> Vec<DocumentRequest> {
        std::mem::take(&mut *self.document_requests.borrow_mut())
    }

    pub(crate) fn document_state_views(&self) -> Vec<UiNodeId> {
        self.document_state_handlers
            .borrow()
            .keys()
            .copied()
            .collect()
    }

    pub(crate) fn publish_document_state(
        &self,
        view: UiNodeId,
        state: DocumentStatus,
    ) -> mlua::Result<()> {
        let callback = {
            let mut handlers = self.document_state_handlers.borrow_mut();
            let Some(handler) = handlers.get_mut(&view) else {
                return Ok(());
            };
            if handler.last.as_ref() == Some(&state) {
                return Ok(());
            }
            let callback = self
                .lua
                .registry_value::<mlua::Function>(&handler.callback)?;
            handler.last = Some(state.clone());
            callback
        };
        let state = document_status_table(&self.lua, state)?;
        LuaCallbackState::new(self).run(|| callback.call::<()>(state))
    }

    pub(crate) fn finish_document_request(
        &self,
        token: u64,
        result: std::io::Result<DocumentStatus>,
    ) -> mlua::Result<()> {
        let Some(key) = self.document_callbacks.borrow_mut().remove(&token) else {
            return Ok(());
        };
        let callback: mlua::Function = self.lua.registry_value(&key)?;
        let (status, error) = match result {
            Ok(status) => {
                let table = document_status_table(&self.lua, status)?;
                (Some(table), None)
            }
            Err(error) => (None, Some(error.to_string())),
        };
        LuaCallbackState::new(self).run(|| callback.call::<()>((status, error)))
    }
}

fn document_status_table(lua: &mlua::Lua, status: DocumentStatus) -> mlua::Result<mlua::Table> {
    let table = lua.create_table()?;
    table.set("document_id", status.document_id)?;
    table.set("version", status.version)?;
    table.set("dirty", status.dirty)?;
    table.set(
        "outcome",
        match status.outcome {
            crate::document_files::DocumentOutcome::ExitReady => "exit_ready",
            crate::document_files::DocumentOutcome::Ready => "ready",
            crate::document_files::DocumentOutcome::Closed => "closed",
            crate::document_files::DocumentOutcome::NeedsPath => "needs_path",
            crate::document_files::DocumentOutcome::NeedsOpenPath => "needs_open_path",
            crate::document_files::DocumentOutcome::Cancelled => "cancelled",
        },
    )?;
    table.set("path", status.path)?;
    let documents = lua.create_table()?;
    for (index, doc) in status.documents.into_iter().enumerate() {
        documents.set(index + 1, document_status_table(lua, doc)?)?;
    }
    table.set("documents", documents)?;
    Ok(table)
}
