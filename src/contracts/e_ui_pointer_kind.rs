#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiPointerKind {
    DragStart,
    DragMove,
    DragEnd,
    MiddleClick,
    Wheel,
}
