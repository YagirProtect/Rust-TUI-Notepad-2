use crate::contracts::UiNodeId;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct UiInteractionState {
    pub hovered_button: Option<UiNodeId>,
    // Keyboard focus is independent of pointer position and does not change brightness.
    pub focused_button: Option<UiNodeId>,
    pub focused_input: Option<UiNodeId>,
    // Show the pressed state while the pointer remains over the captured button.
    pub pressed_button: Option<UiNodeId>,
}
