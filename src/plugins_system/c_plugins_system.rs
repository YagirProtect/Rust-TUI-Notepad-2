use crate::command_system::CommandSystem;
use std::cell::RefCell;
use std::io;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::lua_bridge::LuaBridge;
use super::{Plugin, PluginCatalog};
use crate::contracts::{UiCommand, UiEvent};

pub struct PluginsSystem {
    pub(super) bridge: LuaBridge,
    pub(super) catalog: Rc<RefCell<PluginCatalog>>,
}

impl PluginsSystem {
    pub(crate) fn take_replace_requests(&self) -> Vec<crate::editor_controls::ReplaceRequest> {
        self.bridge.take_replace_requests()
    }
    pub(crate) fn finish_replacement(
        &self,
        token: u64,
        result: io::Result<crate::editor_controls::ReplaceResult>,
    ) {
        if let Err(error) = self.bridge.finish_replacement(token, result) {
            let _ = yaglog::Logger::log_error_with("Replace callback", error);
        }
    }
    pub(crate) fn take_document_searches(&self) -> Vec<super::lua_bridge::DocumentSearchRequest> {
        self.bridge.take_document_searches()
    }
    pub(crate) fn take_selection_requests(&self) -> Vec<crate::editor_controls::SelectionRequest> {
        self.bridge.take_selection_requests()
    }
    pub(crate) fn finish_document_search(
        &self,
        token: u64,
        result: Option<crate::contracts::DocumentSearchResult>,
    ) {
        if let Err(error) = self.bridge.finish_document_search(token, result) {
            let _ = yaglog::Logger::log_error_with("Search callback", error);
        }
    }
    pub(crate) fn has_input_handlers(&self) -> bool {
        self.bridge.has_input_handlers()
    }
    pub(crate) fn transform_editor_input(
        &self,
        input: &crate::contracts::EditorInput,
    ) -> Option<crate::contracts::EditorInputChange> {
        self.bridge.transform_editor_input(input)
    }
    pub(crate) fn has_document_watchers(&self) -> bool {
        self.bridge.has_document_watchers()
    }
    pub(crate) fn publish_documents(&self, documents: &[crate::document_files::DocumentInfo]) {
        if let Err(error) = self.bridge.publish_documents(documents) {
            let _ = yaglog::Logger::log_error_with("Document events", error);
        }
    }
    pub(crate) fn take_document_reads(&self) -> Vec<super::lua_bridge::DocumentReadRequest> {
        self.bridge.take_document_reads()
    }
    pub(crate) fn finish_document_read(
        &self,
        token: u64,
        snapshot: Option<crate::contracts::DocumentSnapshot>,
    ) {
        if let Err(error) = self.bridge.finish_document_read(token, snapshot) {
            let _ = yaglog::Logger::log_error_with("Document read callback", error);
        }
    }
    pub(crate) fn take_decoration_updates(&self) -> Vec<crate::editor_controls::DecorationUpdate> {
        self.bridge.take_decoration_updates()
    }
    pub(crate) fn has_editor_state_subscribers(&self) -> bool {
        self.bridge.has_editor_state_subscribers()
    }

    pub(crate) fn publish_editor_state(
        &self,
        state: Option<crate::editor_controls::EditorState>,
        document: Option<crate::document_files::DocumentStatus>,
    ) {
        if let Err(error) = self.bridge.publish_editor_state(state, document) {
            let _ = yaglog::Logger::log_error_with("Editor state", error);
        }
    }

    pub(crate) fn take_generated_text_requests(
        &self,
    ) -> Vec<crate::editor_controls::GeneratedTextRequest> {
        self.bridge.take_generated_text_requests()
    }
    pub(crate) fn layout_views(&self) -> Vec<crate::contracts::UiNodeId> {
        self.bridge.layout_views()
    }
    pub(crate) fn publish_layout(
        &self,
        id: crate::contracts::UiNodeId,
        layout: crate::contracts::UiLayoutSnapshot,
    ) {
        if let Err(error) = self.bridge.publish_layout(id, layout) {
            let _ = yaglog::Logger::log_error_with("Layout callback", error);
        }
    }
    pub(crate) fn document_state_views(&self) -> Vec<crate::contracts::UiNodeId> {
        self.bridge.document_state_views()
    }
    pub(crate) fn publish_document_state(
        &self,
        view: crate::contracts::UiNodeId,
        state: crate::document_files::DocumentStatus,
    ) {
        if let Err(error) = self.bridge.publish_document_state(view, state) {
            let _ = yaglog::Logger::log_error_with("Document state callback", error);
        }
    }
    pub(crate) fn request_exit(&self) {
        if let Err(error) = self.bridge.request_exit() {
            let _ = yaglog::Logger::log_error_with("Exit", error);
        }
    }
    pub(crate) fn take_document_requests(&self) -> Vec<crate::document_files::DocumentRequest> {
        self.bridge.take_document_requests()
    }
    pub(crate) fn finish_document_request(
        &self,
        token: u64,
        result: io::Result<crate::document_files::DocumentStatus>,
    ) {
        if let Err(error) = self.bridge.finish_document_request(token, result) {
            let _ = yaglog::Logger::log_error_with("Document callback", error);
        }
    }
    pub(crate) fn retain_ui_handlers(
        &self,
        alive: &std::collections::HashSet<crate::contracts::UiNodeId>,
    ) {
        self.bridge.retain_ui_handlers(alive);
    }
    pub(crate) fn command_system(&self) -> Rc<RefCell<CommandSystem>> {
        self.bridge.command_system.clone()
    }
    pub fn handle_ui_event(&self, event: &UiEvent) {
        if let Err(error) = self.bridge.handle_ui_event(event) {
            let _ = yaglog::Logger::log_error_with("Lua UI callback", error);
        }
    }
    #[must_use]
    pub fn plugins(&self) -> std::cell::Ref<'_, [Plugin]> {
        std::cell::Ref::map(self.catalog.borrow(), |catalog| catalog.plugins())
    }

    #[must_use]
    pub fn take_commands(&self) -> Vec<UiCommand> {
        self.bridge.take_commands()
    }

    pub fn tick(&mut self, now: Instant) {
        // The bridge has already logged callback errors through yaglog; they do not stop the application.
        let _ = self.bridge.tick(now);
    }

    #[must_use]
    pub fn poll_timeout(&self, now: Instant, maximum: Duration) -> Duration {
        self.bridge.poll_timeout(now, maximum)
    }
}
