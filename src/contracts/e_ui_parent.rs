use crate::contracts::e_ui_region::UiRegion;
use crate::contracts::ui_node::UiNodeId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiParent {
    Root,
    Region(UiRegion),
    Node(UiNodeId),
}
