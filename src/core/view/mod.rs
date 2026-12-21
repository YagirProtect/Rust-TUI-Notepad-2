//! Per-view selection and cursor movement; documents do not own caret state.

pub mod c_editor_view;
pub mod c_selection;
pub mod e_direction;

#[cfg(test)]
mod tests;
