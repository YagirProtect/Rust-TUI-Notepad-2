use crate::contracts::e_ui_content::UiContent;
use crate::contracts::e_ui_parent::UiParent;
use crate::contracts::ui_layout::UiLayout;
use crate::contracts::ui_node::{UiNode, UiNodeId};
use crate::contracts::ui_style::UiStyle;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiCommand {
    SetEditorGenerated {
        id: UiNodeId,
    },
    SetEditorLineNumbers {
        id: UiNodeId,
        enabled: bool,
    },
    SetWheelTarget {
        id: UiNodeId,
        enabled: bool,
    },
    MoveChild {
        id: UiNodeId,
        index: usize,
    },
    SetDialogInput {
        id: UiNodeId,
        input: UiNodeId,
    },
    SetZIndex {
        id: UiNodeId,
        z_index: i32,
    },
    ClosePopup {
        id: UiNodeId,
    },
    CloseDialog {
        id: UiNodeId,
    },
    SetDialogHeader {
        id: UiNodeId,
        header: UiNodeId,
        draggable: bool,
    },
    Create {
        parent: UiParent,
        node: UiNode,
    },
    SetContent {
        id: UiNodeId,
        content: UiContent,
    },
    SetLayout {
        id: UiNodeId,
        layout: UiLayout,
    },
    SetStyle {
        id: UiNodeId,
        style: UiStyle,
    },
    SetVisible {
        id: UiNodeId,
        visible: bool,
    },
    Remove {
        id: UiNodeId,
    },
}
