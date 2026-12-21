use crate::contracts::e_ui_size::UiSize;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct UiLayout {
    pub position: super::UiPosition,
    pub width: UiSize,
    pub height: UiSize,
    pub gap: u16,
}
