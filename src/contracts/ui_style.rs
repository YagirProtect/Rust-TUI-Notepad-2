use super::{UiHorizontalAlign, UiVerticalAlign};
use crate::contracts::e_ui_color::UiColor;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct UiStyle {
    pub foreground: Option<UiColor>,
    pub background: Option<UiColor>,
    pub selection_foreground: Option<UiColor>,
    pub selection_background: Option<UiColor>,
    pub bold: bool,
    pub horizontal_align: UiHorizontalAlign,
    pub vertical_align: UiVerticalAlign,
}
