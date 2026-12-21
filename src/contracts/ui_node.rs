use crate::contracts::e_ui_content::UiContent;
use crate::contracts::ui_layout::UiLayout;
use crate::contracts::ui_style::UiStyle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UiNodeId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiNode {
    pub z_index: i32,
    pub id: UiNodeId,
    pub layout: UiLayout,
    pub style: UiStyle,
    pub visible: bool,
    pub content: UiContent,
}
