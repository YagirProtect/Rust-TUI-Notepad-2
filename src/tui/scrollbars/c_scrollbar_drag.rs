use crate::contracts::{ScrollOrientation, UiNodeId};

pub(super) struct ScrollBarDrag {
    pub(super) id: UiNodeId,
    pub(super) target: UiNodeId,
    pub(super) orientation: ScrollOrientation,
    pub(super) grab: usize,
}
