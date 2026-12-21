use super::c_lua_callback_state::LuaCallbackState;
use super::{DocumentSearchRequest, LuaBridge};
use crate::contracts::{DocumentSearchResult, UiNodeId};
use crate::editor_controls::SelectionRequest;

impl LuaBridge {
    pub(super) fn register_search_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let documents: mlua::Table = editor.get("documents")?;
        let state = self.document_api.clone();
        let next = self.next_id.clone();
        documents.set(
            "find",
            self.lua.create_function(
                move |lua,
                      (owner, document_id, query, match_case, callback): (
                    u64,
                    u64,
                    String,
                    mlua::Value,
                    mlua::Function,
                )| {
                    let mlua::Value::Boolean(match_case) = match_case else {
                        return Err(mlua::Error::external("Match case must be a boolean"));
                    };
                    let token = next.get();
                    let following = token
                        .checked_add(1)
                        .ok_or_else(|| mlua::Error::external("Identifiers exhausted"))?;
                    let callback = lua.create_registry_value(callback)?;
                    let mut state = state.borrow_mut();
                    state.callbacks.insert(token, (UiNodeId(owner), callback));
                    state.searches.push(DocumentSearchRequest {
                        token,
                        document_id,
                        query,
                        match_case,
                    });
                    next.set(following);
                    Ok(())
                },
            )?,
        )?;
        let state = self.document_api.clone();
        editor.set(
            "set_selection",
            self.lua.create_function(move |_, options: mlua::Table| {
                let request = SelectionRequest {
                    owner: UiNodeId(options.get("owner")?),
                    view: UiNodeId(options.get("view")?),
                    document_id: options.get("document_id")?,
                    version: options.get("version")?,
                    anchor: options.get("anchor")?,
                    head: options.get("head")?,
                };
                state.borrow_mut().selections.push(request);
                Ok(())
            })?,
        )?;
        self.lua
            .load(include_str!("../../../lua/ui/find_dialog.lua"))
            .set_name("editor.find_dialog")
            .call::<()>(editor.clone())
    }

    pub(crate) fn take_document_searches(&self) -> Vec<DocumentSearchRequest> {
        std::mem::take(&mut self.document_api.borrow_mut().searches)
    }
    pub(crate) fn take_selection_requests(&self) -> Vec<SelectionRequest> {
        std::mem::take(&mut self.document_api.borrow_mut().selections)
    }
    pub(crate) fn finish_document_search(
        &self,
        token: u64,
        result: Option<DocumentSearchResult>,
    ) -> mlua::Result<()> {
        let Some((_, key)) = self.document_api.borrow_mut().callbacks.remove(&token) else {
            return Ok(());
        };
        let callback: mlua::Function = self.lua.registry_value(&key)?;
        let (value, error) = if let Some(result) = result {
            let value = self.lua.create_table()?;
            value.set("document_id", result.document_id)?;
            value.set("version", result.version)?;
            let matches = self.lua.create_table()?;
            for (index, range) in result.matches.into_iter().enumerate() {
                let item = self.lua.create_table()?;
                item.set("start", range.start)?;
                item.set("end", range.end)?;
                matches.set(index + 1, item)?;
            }
            value.set("matches", matches)?;
            (Some(value), None)
        } else {
            (None, Some("Document is closed"))
        };
        LuaCallbackState::new(self).run(|| callback.call::<()>((value, error)))
    }
}
