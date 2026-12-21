use super::LuaBridge;
use crate::contracts::UiNodeId;
use crate::editor_controls::GeneratedTextRequest;
use std::rc::Rc;

impl LuaBridge {
    pub(super) fn register_generated_text_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let requests = Rc::clone(&self.generated_text_requests);
        let callbacks = Rc::clone(&self.document_callbacks);
        let next = Rc::clone(&self.next_id);
        editor.set(
            "set_generated_text",
            self.lua.create_function(
                move |lua,
                      (view, text, expected_document, callback): (
                    u64,
                    String,
                    Option<u64>,
                    mlua::Function,
                )| {
                    let token = next.get();
                    let following = token
                        .checked_add(1)
                        .ok_or_else(|| mlua::Error::external("Identifiers exhausted"))?;
                    let callback = lua.create_registry_value(callback)?;
                    callbacks.borrow_mut().insert(token, callback);
                    next.set(following);
                    requests.borrow_mut().push(GeneratedTextRequest {
                        token,
                        view: UiNodeId(view),
                        text,
                        expected_document,
                    });
                    Ok(())
                },
            )?,
        )?;
        self.lua
            .load(include_str!("../../../lua/ui/generated_editor.lua"))
            .set_name("editor.create_generated_editor")
            .call::<()>(editor.clone())
    }

    pub(crate) fn take_generated_text_requests(&self) -> Vec<GeneratedTextRequest> {
        std::mem::take(&mut *self.generated_text_requests.borrow_mut())
    }
}
