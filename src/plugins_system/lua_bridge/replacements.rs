use super::LuaBridge;
use super::c_lua_callback_state::LuaCallbackState;
use crate::contracts::UiNodeId;
use crate::editor_controls::{ReplaceRequest, ReplaceResult};
use std::io;

impl LuaBridge {
    pub(super) fn register_replacement_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let documents: mlua::Table = editor.get("documents")?;
        let state = self.document_api.clone();
        let next = self.next_id.clone();
        documents.set(
            "replace",
            self.lua.create_function(
                move |lua, (options, callback): (mlua::Table, mlua::Function)| {
                    let range = options
                        .get::<Option<mlua::Table>>("range")?
                        .map(|range| Ok::<_, mlua::Error>(range.get("start")?..range.get("end")?))
                        .transpose()?;
                    let match_case: mlua::Value = options.get("match_case")?;
                    let mlua::Value::Boolean(match_case) = match_case else {
                        return Err(mlua::Error::external("Match case must be a boolean"));
                    };
                    let token = next.get();
                    let following = token
                        .checked_add(1)
                        .ok_or_else(|| mlua::Error::external("Identifiers exhausted"))?;
                    let request = ReplaceRequest {
                        token,
                        owner: UiNodeId(options.get("owner")?),
                        view: UiNodeId(options.get("view")?),
                        document_id: options.get("document_id")?,
                        version: options.get("version")?,
                        query: options.get("query")?,
                        replacement: options.get("replacement")?,
                        match_case,
                        range,
                    };
                    let key = lua.create_registry_value(callback)?;
                    let mut state = state.borrow_mut();
                    state.callbacks.insert(token, (request.owner, key));
                    state.replacements.push(request);
                    next.set(following);
                    Ok(())
                },
            )?,
        )
    }

    pub(crate) fn take_replace_requests(&self) -> Vec<ReplaceRequest> {
        std::mem::take(&mut self.document_api.borrow_mut().replacements)
    }

    pub(crate) fn finish_replacement(
        &self,
        token: u64,
        result: io::Result<ReplaceResult>,
    ) -> mlua::Result<()> {
        let Some((_, key)) = self.document_api.borrow_mut().callbacks.remove(&token) else {
            return Ok(());
        };
        let callback: mlua::Function = self.lua.registry_value(&key)?;
        let (value, error) = match result {
            Ok(result) => {
                let value = self.lua.create_table()?;
                value.set("document_id", result.document_id)?;
                value.set("version", result.version)?;
                value.set("count", result.count)?;
                value.set("position", result.position)?;
                (Some(value), None)
            }
            Err(error) => (None, Some(error.to_string())),
        };
        LuaCallbackState::new(self).run(|| callback.call::<()>((value, error)))
    }
}
