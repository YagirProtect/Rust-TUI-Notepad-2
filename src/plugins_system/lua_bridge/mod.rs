//! Public Lua bindings and deferred request queues. Release RefCell borrows before invoking Lua.

mod application;
mod buttons;
mod c_document_read_request;
mod c_document_search_request;
mod c_lua_bridge;
mod c_lua_callback_state;
mod c_lua_environment_checkpoint;
mod c_lua_execution_budget;
mod c_lua_execution_guard;
mod c_lua_timer;
mod c_parent_scope;
mod c_published_editor_state;
mod callbacks;
mod dialogs;
mod documents;
mod replacements;
mod search;
pub(crate) use c_document_search_request::DocumentSearchRequest;
mod c_document_api_checkpoint;
mod c_document_api_state;
mod c_documents_subscription;
mod document_access;
mod modules;
pub(crate) use c_document_read_request::DocumentReadRequest;
mod c_document_state_subscription;
mod c_editor_state_subscription;
mod c_layout_subscription;
mod commands;
mod configuration;
mod containers;
mod editor_input;
mod editor_state;
mod editors;
mod files;
mod generated_text;
mod initialization;
mod layout_callbacks;
mod plugins;
mod pointer_callbacks;
mod popups;
mod preferences;
mod scrollbars;
mod text;
mod text_inputs;
mod timers;
mod ui_options;

pub(crate) use c_lua_bridge::LuaBridge;
use c_lua_timer::LuaTimer;

#[cfg(test)]
pub(crate) mod tests;
