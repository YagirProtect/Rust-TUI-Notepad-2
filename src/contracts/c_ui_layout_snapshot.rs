#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiLayoutSnapshot {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub viewport_x: u16,
    pub viewport_y: u16,
    pub viewport_width: u16,
    pub viewport_height: u16,
}
