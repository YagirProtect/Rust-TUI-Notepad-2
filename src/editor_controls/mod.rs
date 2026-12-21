//! Binds UI editor nodes to independent core views, focus, scrolling, and decorations.

mod c_decoration_update;
mod c_document_decorations;
mod c_editor_control;
mod decorations;
pub(crate) use c_decoration_update::DecorationUpdate;
mod c_editor_controls;
mod c_editor_state;
mod c_replace_request;
mod c_replace_result;
mod c_selection_request;
mod replacements;
mod selection_requests;
pub(crate) use c_editor_state::EditorState;
pub(crate) use c_replace_request::ReplaceRequest;
pub(crate) use c_replace_result::ReplaceResult;
pub(crate) use c_selection_request::SelectionRequest;
mod c_generated_text_request;
mod generated_text;
pub(crate) use c_generated_text_request::GeneratedTextRequest;
mod commands;
mod e_clipboard_action;
mod e_history_action;
pub(crate) use e_clipboard_action::ClipboardAction;
pub(crate) use e_history_action::HistoryAction;
mod input_hooks;
mod keyboard;
mod mouse;
mod scrolling;
mod snapshots;
mod synchronization;

use c_editor_control::EditorControl;
pub(crate) use c_editor_controls::EditorControls;

#[cfg(test)]
mod tests;
