use crate::contracts::{UiNode, UiNodeId, UiParent};

#[derive(Clone)]
pub(super) struct NodeEntry {
    pub(super) generated: bool,
    pub(super) line_numbers: bool,
    pub(super) wheel_target: bool,
    pub(super) node: UiNode,
    pub(super) parent: UiParent,
    pub(super) children: Vec<UiNodeId>,
}
