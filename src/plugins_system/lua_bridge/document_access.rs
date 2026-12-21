use super::c_document_read_request::DocumentReadRequest;
use super::c_documents_subscription::DocumentsSubscription;
use super::c_lua_callback_state::LuaCallbackState;
use super::{LuaBridge, ui_options};
use crate::contracts::{DocumentSnapshot, TextDecoration, UiNodeId};
use crate::document_files::DocumentInfo;
use crate::editor_controls::DecorationUpdate;
use std::collections::BTreeMap;

impl LuaBridge {
    pub(super) fn register_document_access_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let api = self.lua.create_table()?;
        let state = self.document_api.clone();
        api.set(
            "watch",
            self.lua.create_function(
                move |lua, (owner, callback): (u64, Option<mlua::Function>)| {
                    let owner = UiNodeId(owner);
                    if let Some(callback) = callback {
                        let callback = lua.create_registry_value(callback)?;
                        state.borrow_mut().watchers.insert(
                            owner,
                            DocumentsSubscription {
                                callback,
                                last: BTreeMap::new(),
                            },
                        );
                    } else {
                        state.borrow_mut().watchers.remove(&owner);
                    }
                    Ok(())
                },
            )?,
        )?;
        let state = self.document_api.clone();
        let next = self.next_id.clone();
        api.set(
            "read",
            self.lua.create_function(
                move |lua, (owner, document_id, callback): (u64, u64, mlua::Function)| {
                    let token = next.get();
                    let following = token
                        .checked_add(1)
                        .ok_or_else(|| mlua::Error::external("Identifiers exhausted"))?;
                    let callback = lua.create_registry_value(callback)?;
                    let mut state = state.borrow_mut();
                    state.callbacks.insert(token, (UiNodeId(owner), callback));
                    state.reads.push(DocumentReadRequest { token, document_id });
                    next.set(following);
                    Ok(())
                },
            )?,
        )?;
        editor.set("documents", api)?;
        let state = self.document_api.clone();
        editor.set(
            "set_text_decorations",
            self.lua.create_function(
                move |_, (owner, document_id, version, values): (u64, u64, u64, mlua::Table)| {
                    let mut spans = Vec::with_capacity(values.raw_len());
                    for value in values.sequence_values::<mlua::Table>() {
                        let value = value?;
                        let foreground =
                            ui_options::color(value.get("foreground")?)?.ok_or_else(|| {
                                mlua::Error::external("Text decoration foreground is required")
                            })?;
                        spans.push(TextDecoration {
                            range: value.get("start")?..value.get("end")?,
                            foreground,
                        });
                    }
                    state.borrow_mut().decorations.push(DecorationUpdate {
                        owner: UiNodeId(owner),
                        document_id,
                        version,
                        spans,
                    });
                    Ok(())
                },
            )?,
        )
    }

    pub(crate) fn has_document_watchers(&self) -> bool {
        !self.document_api.borrow().watchers.is_empty()
    }

    pub(crate) fn publish_documents(&self, documents: &[DocumentInfo]) -> mlua::Result<()> {
        let current: BTreeMap<_, _> = documents
            .iter()
            .map(|info| (info.document_id, info.clone()))
            .collect();
        let mut owners: Vec<_> = self
            .document_api
            .borrow()
            .watchers
            .keys()
            .copied()
            .collect();
        owners.sort_by_key(|owner| owner.0);
        for owner in owners {
            let (callback, events) = {
                let mut state = self.document_api.borrow_mut();
                let Some(watcher) = state.watchers.get_mut(&owner) else {
                    continue;
                };
                if watcher.last == current {
                    continue;
                }
                let mut events = Vec::new();
                for (&id, old) in &watcher.last {
                    if !current.contains_key(&id) {
                        events.push(("closed", old.clone()));
                    }
                }
                for (&id, info) in &current {
                    let kind = match watcher.last.get(&id) {
                        None => "opened",
                        Some(old) if old.version != info.version => "changed",
                        Some(old) if old.path != info.path => "path_changed",
                        _ => continue,
                    };
                    events.push((kind, info.clone()));
                }
                let callback: mlua::Function = self.lua.registry_value(&watcher.callback)?;
                watcher.last = current.clone();
                (callback, events)
            };
            for (kind, info) in events {
                // An earlier callback may have removed the subscription.
                if !self.document_api.borrow().watchers.contains_key(&owner) {
                    break;
                }
                let event = self.lua.create_table()?;
                event.set("kind", kind)?;
                event.set("document_id", info.document_id)?;
                event.set("version", info.version)?;
                event.set("path", info.path)?;
                event.set("read_only", info.read_only)?;
                if let Err(error) = LuaCallbackState::new(self).run(|| callback.call::<()>(event)) {
                    let _ = yaglog::Logger::log_error_with("Document watcher", error);
                }
            }
        }
        Ok(())
    }

    pub(crate) fn take_document_reads(&self) -> Vec<DocumentReadRequest> {
        std::mem::take(&mut self.document_api.borrow_mut().reads)
    }

    pub(crate) fn finish_document_read(
        &self,
        token: u64,
        snapshot: Option<DocumentSnapshot>,
    ) -> mlua::Result<()> {
        let Some((_, key)) = self.document_api.borrow_mut().callbacks.remove(&token) else {
            return Ok(());
        };
        let callback: mlua::Function = self.lua.registry_value(&key)?;
        let (value, error) = if let Some(snapshot) = snapshot {
            let value = self.lua.create_table()?;
            value.set("document_id", snapshot.document_id)?;
            value.set("version", snapshot.version)?;
            value.set("text", snapshot.text)?;
            (Some(value), None)
        } else {
            (None, Some("Document is closed"))
        };
        LuaCallbackState::new(self).run(|| callback.call::<()>((value, error)))
    }

    pub(crate) fn take_decoration_updates(&self) -> Vec<DecorationUpdate> {
        std::mem::take(&mut self.document_api.borrow_mut().decorations)
    }
}
