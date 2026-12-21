use super::UiNodeId;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum UiPosition {
    #[default]
    Flow,
    Centered,
    Absolute {
        x: i32,
        y: i32,
    },
    Anchored {
        target: UiNodeId,
        placement: UiPlacement,
    },
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum UiPlacement {
    #[default]
    BelowStart,
    AboveStart,
}
