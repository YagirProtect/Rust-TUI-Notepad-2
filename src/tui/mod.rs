//! Terminal lifecycle, input, layout, and painting from prepared model snapshots.

pub(crate) mod c_click_tracker;
pub mod c_terminal_session;
pub mod c_ui_renderer;
pub(crate) mod clipping;
pub mod layout;
pub(crate) mod popups;
pub(crate) mod scrollbars;
pub(crate) mod shortcuts;
pub(crate) mod terminal_input;
mod text_inputs;
pub mod ui_tree;

pub mod c_ui_input;
pub mod c_ui_interaction_state;
#[cfg(test)]
mod tests;
// Document/EditorView own editing operations and history;
// controls own display and input handling.
