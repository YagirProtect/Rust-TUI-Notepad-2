#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiContent {
    Dialog {
        panel: super::UiNodeId,
        backdrop_dim: u8,
        header: Option<super::UiNodeId>,
        draggable: bool,
        input: Option<super::UiNodeId>,
    },
    Popup {
        panel: super::UiNodeId,
    },
    ScrollBar {
        target: super::UiNodeId,
        orientation: super::ScrollOrientation,
        auto_hide: bool,
    },
    Text {
        text: String,
        wrap: bool,
    },
    TextInput {
        text: String,
        cursor: usize,
        anchor: usize,
    },
    Button {
        action: String,
    },
    DragButton {
        action: String,
    },
    Editor {
        document_id: Option<u64>,
    },
    Row,
    MaskedRow,
    Column,
}
