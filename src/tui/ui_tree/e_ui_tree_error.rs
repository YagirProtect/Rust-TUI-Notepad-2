use crate::contracts::UiNodeId;
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiTreeError {
    NotEditor(UiNodeId),
    CannotReorderRoot(UiNodeId),
    InvalidChildIndex { parent: UiNodeId, index: usize },
    NotPopup(UiNodeId),
    NotDialog(UiNodeId),
    DialogRequiresRoot(UiNodeId),
    InvalidDialogHeader(UiNodeId),
    DuplicateId(UiNodeId),
    NodeNotFound(UiNodeId),
    ParentNotContainer(UiNodeId),
    ContainerHasChildren(UiNodeId),
}

impl fmt::Display for UiTreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotEditor(id) => write!(formatter, "UI node {} is not an editor", id.0),
            Self::CannotReorderRoot(id) => {
                write!(formatter, "cannot reorder root UI node {} as a child", id.0)
            }
            Self::InvalidChildIndex { parent, index } => write!(
                formatter,
                "child index {index} is out of bounds for UI node {}",
                parent.0
            ),
            Self::NotPopup(id) => write!(formatter, "UI node {} is not a popup", id.0),
            Self::NotDialog(id) => write!(formatter, "UI node {} is not a dialog", id.0),
            Self::DialogRequiresRoot(id) => {
                write!(formatter, "dialog {} must be a root UI node", id.0)
            }
            Self::InvalidDialogHeader(id) => write!(
                formatter,
                "UI node {} cannot be used as a dialog header",
                id.0
            ),
            Self::DuplicateId(id) => write!(formatter, "UI node {} already exists", id.0),
            Self::NodeNotFound(id) => write!(formatter, "UI node {} does not exist", id.0),
            Self::ParentNotContainer(id) => {
                write!(formatter, "parent UI node {} is not a container", id.0)
            }
            Self::ContainerHasChildren(id) => {
                write!(formatter, "UI node {} still has children", id.0)
            }
        }
    }
}

impl Error for UiTreeError {}
