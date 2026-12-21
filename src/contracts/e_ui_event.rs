use crate::contracts::ui_node::UiNodeId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiEvent {
    InputFocusChanged {
        previous: Option<UiNodeId>,
        current: Option<UiNodeId>,
        column: Option<usize>,
    },
    Pointer {
        id: UiNodeId,
        kind: super::UiPointerKind,
        x: u16,
        y: u16,
        delta_x: i16,
        delta_y: i16,
    },
    InputKey {
        id: UiNodeId,
        key: String,
        text: Option<String>,
    },
    ScrollRequested {
        target: super::UiNodeId,
        orientation: super::ScrollOrientation,
        offset: usize,
    },
    ActionInvoked {
        id: UiNodeId,
        action: String,
    },
    CommandRejected {
        id: UiNodeId,
        reason: String,
    },
}
