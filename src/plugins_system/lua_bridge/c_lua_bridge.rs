use super::c_document_api_state::DocumentApiState;
use super::c_document_state_subscription::DocumentStateSubscription;
use super::c_editor_state_subscription::EditorStateSubscription;
use super::c_layout_subscription::LayoutSubscription;
use super::c_lua_execution_budget::LuaExecutionBudget;
use crate::document_files::DocumentRequest;
use crate::editor_controls::GeneratedTextRequest;
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use super::LuaTimer;
use crate::command_system::CommandSystem;
use crate::contracts::UiCommand;
use crate::contracts::UiNodeId;

/// Interpreter and host-side registrations owned by `PluginsSystem`.
///
/// Bindings queue requests instead of retaining mutable application borrows while
/// Lua runs. Registry keys keep callbacks alive until their owning control is removed.
pub(crate) struct LuaBridge {
    pub(super) execution_budget: Rc<LuaExecutionBudget>,
    pub(super) input_handlers: Rc<RefCell<HashMap<UiNodeId, mlua::RegistryKey>>>,
    pub(super) document_api: Rc<RefCell<DocumentApiState>>,
    pub(super) editor_state_handlers: Rc<RefCell<HashMap<UiNodeId, EditorStateSubscription>>>,
    pub(super) generated_text_requests: Rc<RefCell<Vec<GeneratedTextRequest>>>,
    pub(super) pointer_handlers: Rc<RefCell<HashMap<UiNodeId, mlua::RegistryKey>>>,
    pub(super) layout_handlers: Rc<RefCell<HashMap<UiNodeId, LayoutSubscription>>>,
    pub(super) document_state_handlers: Rc<RefCell<HashMap<UiNodeId, DocumentStateSubscription>>>,
    pub(super) document_requests: Rc<RefCell<Vec<DocumentRequest>>>,
    pub(super) document_callbacks: Rc<RefCell<HashMap<u64, mlua::RegistryKey>>>,
    pub(crate) command_system: Rc<RefCell<CommandSystem>>,
    pub(super) lua: mlua::Lua,
    pub(super) commands: Rc<RefCell<Vec<UiCommand>>>,
    pub(super) timers: Rc<RefCell<Vec<LuaTimer>>>,
    pub(super) started_at: Instant,
    pub(super) next_id: Rc<Cell<u64>>,
    pub(super) current_parent: Rc<Cell<Option<UiNodeId>>>,
    pub(super) action_handlers: Rc<RefCell<HashMap<UiNodeId, mlua::RegistryKey>>>,
}

impl LuaBridge {
    pub(crate) fn take_commands(&self) -> Vec<UiCommand> {
        std::mem::take(&mut *self.commands.borrow_mut())
    }
}
