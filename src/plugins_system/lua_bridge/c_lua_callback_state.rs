use super::c_document_api_state::DocumentApiState;
use super::c_document_state_subscription::DocumentStateSubscription;
use super::c_editor_state_subscription::EditorStateSubscription;
use super::c_layout_subscription::LayoutSubscription;
use super::c_lua_execution_budget::LuaExecutionBudget;
use crate::document_files::DocumentRequest;
use crate::editor_controls::GeneratedTextRequest;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use super::{LuaBridge, LuaTimer};
use crate::command_system::CommandSystem;
use crate::contracts::{UiCommand, UiNodeId};

// Shared execution boundary for button callbacks, timers, and named commands.
#[derive(Clone)]
pub(super) struct LuaCallbackState {
    execution_budget: Rc<LuaExecutionBudget>,
    input_handlers: Rc<RefCell<HashMap<UiNodeId, mlua::RegistryKey>>>,
    document_api: Rc<RefCell<DocumentApiState>>,
    editor_state_handlers: Rc<RefCell<HashMap<UiNodeId, EditorStateSubscription>>>,
    generated_text_requests: Rc<RefCell<Vec<GeneratedTextRequest>>>,
    pointer_handlers: Rc<RefCell<HashMap<UiNodeId, mlua::RegistryKey>>>,
    layout_handlers: Rc<RefCell<HashMap<UiNodeId, LayoutSubscription>>>,
    document_state_handlers: Rc<RefCell<HashMap<UiNodeId, DocumentStateSubscription>>>,
    document_requests: Rc<RefCell<Vec<DocumentRequest>>>,
    document_callbacks: Rc<RefCell<HashMap<u64, mlua::RegistryKey>>>,
    commands: Rc<RefCell<Vec<UiCommand>>>,
    timers: Rc<RefCell<Vec<LuaTimer>>>,
    next_id: Rc<Cell<u64>>,
    action_handlers: Rc<RefCell<HashMap<UiNodeId, mlua::RegistryKey>>>,
    command_system: Weak<RefCell<CommandSystem>>,
}

impl LuaCallbackState {
    pub(super) fn new(bridge: &LuaBridge) -> Self {
        Self {
            execution_budget: bridge.execution_budget.clone(),
            input_handlers: bridge.input_handlers.clone(),
            document_api: bridge.document_api.clone(),
            editor_state_handlers: bridge.editor_state_handlers.clone(),
            generated_text_requests: bridge.generated_text_requests.clone(),
            pointer_handlers: bridge.pointer_handlers.clone(),
            layout_handlers: bridge.layout_handlers.clone(),
            document_state_handlers: bridge.document_state_handlers.clone(),
            document_requests: bridge.document_requests.clone(),
            document_callbacks: bridge.document_callbacks.clone(),
            commands: bridge.commands.clone(),
            timers: bridge.timers.clone(),
            next_id: bridge.next_id.clone(),
            action_handlers: bridge.action_handlers.clone(),
            command_system: Rc::downgrade(&bridge.command_system),
        }
    }

    pub(super) fn call(&self, callback: mlua::Function) -> mlua::Result<()> {
        self.run(|| callback.call::<()>(()))
    }

    pub(super) fn run<T>(&self, callback: impl FnOnce() -> mlua::Result<T>) -> mlua::Result<T> {
        self.run_with_budget(false, callback)
    }

    pub(super) fn run_startup<T>(
        &self,
        callback: impl FnOnce() -> mlua::Result<T>,
    ) -> mlua::Result<T> {
        self.run_with_budget(true, callback)
    }

    fn run_with_budget<T>(
        &self,
        startup: bool,
        callback: impl FnOnce() -> mlua::Result<T>,
    ) -> mlua::Result<T> {
        let _execution = self.execution_budget.enter(startup);
        let command_count = self.commands.borrow().len();
        let document_checkpoint = self.document_api.borrow().checkpoint();
        let request_count = self.document_requests.borrow().len();
        let generated_count = self.generated_text_requests.borrow().len();
        let timer_count = self.timers.borrow().len();
        let first_new_id = self.next_id.get();
        let registry = self.command_system.upgrade();
        let snapshot = registry.as_ref().map(|registry| registry.borrow().clone());
        let result = self.execution_budget.check(callback());
        if result.is_err() {
            self.input_handlers
                .borrow_mut()
                .retain(|id, _| id.0 < first_new_id);
            self.document_api
                .borrow_mut()
                .rollback(first_new_id, document_checkpoint);
            self.editor_state_handlers
                .borrow_mut()
                .retain(|id, _| id.0 < first_new_id);
            self.pointer_handlers
                .borrow_mut()
                .retain(|id, _| id.0 < first_new_id);
            self.layout_handlers
                .borrow_mut()
                .retain(|id, _| id.0 < first_new_id);
            self.document_state_handlers
                .borrow_mut()
                .retain(|id, _| id.0 < first_new_id);
            self.document_requests.borrow_mut().truncate(request_count);
            self.generated_text_requests
                .borrow_mut()
                .truncate(generated_count);
            self.document_callbacks
                .borrow_mut()
                .retain(|token, _| *token < first_new_id);
            self.commands.borrow_mut().truncate(command_count);
            self.timers.borrow_mut().truncate(timer_count);
            self.action_handlers
                .borrow_mut()
                .retain(|id, _| id.0 < first_new_id);
            if let (Some(registry), Some(snapshot)) = (registry, snapshot) {
                registry.borrow_mut().restore(snapshot);
            }
        }
        result
    }
}
