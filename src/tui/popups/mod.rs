//! Modal input capture, popup dismissal, window dragging, and form-field routing.

mod c_dialog_drag;
mod c_popup_event_result;
mod c_popup_input;
mod text_fields;

pub(crate) use c_popup_event_result::PopupEventResult;
pub(crate) use c_popup_input::PopupInput;

#[cfg(test)]
mod tests;
