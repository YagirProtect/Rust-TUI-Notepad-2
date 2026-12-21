use super::c_node_entry::NodeEntry;
use std::collections::HashMap;

use crate::contracts::{UiCommand, UiContent, UiNode, UiNodeId, UiParent, UiRegion};
use crate::tui::ui_tree::e_ui_tree_error::UiTreeError;

#[derive(Clone, Default)]
pub struct UiTree {
    nodes: HashMap<UiNodeId, NodeEntry>,
    roots: Vec<(Option<UiRegion>, UiNodeId)>,
}

impl UiTree {
    /// Apply a plugin's initial UI commands atomically to a staging tree.
    pub(crate) fn apply_batch(&mut self, commands: &[UiCommand]) -> Result<(), UiTreeError> {
        let mut candidate = self.clone();
        for command in commands {
            candidate.apply(command.clone())?;
        }
        *self = candidate;
        Ok(())
    }
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn node(&self, id: UiNodeId) -> Option<&UiNode> {
        self.nodes.get(&id).map(|entry| &entry.node)
    }

    pub fn nodes(&self) -> impl Iterator<Item = &UiNode> {
        self.nodes.values().map(|entry| &entry.node)
    }

    #[must_use]
    pub fn parent(&self, id: UiNodeId) -> Option<UiParent> {
        self.nodes.get(&id).map(|entry| entry.parent)
    }

    #[must_use]
    pub fn children(&self, id: UiNodeId) -> Option<&[UiNodeId]> {
        self.nodes.get(&id).map(|entry| entry.children.as_slice())
    }
    #[must_use]
    pub fn is_wheel_target(&self, id: UiNodeId) -> bool {
        self.nodes.get(&id).is_some_and(|entry| entry.wheel_target)
    }

    #[must_use]
    pub fn editor_line_numbers(&self, id: UiNodeId) -> bool {
        self.nodes.get(&id).is_some_and(|entry| {
            entry.line_numbers && matches!(entry.node.content, UiContent::Editor { .. })
        })
    }

    #[must_use]
    pub fn editor_generated(&self, id: UiNodeId) -> bool {
        self.nodes.get(&id).is_some_and(|entry| {
            entry.generated && matches!(entry.node.content, UiContent::Editor { .. })
        })
    }

    pub fn roots(&self, region: UiRegion) -> impl Iterator<Item = UiNodeId> + '_ {
        self.roots.iter().filter_map(move |(entry_region, id)| {
            if *entry_region == Some(region) {
                Some(*id)
            } else {
                None
            }
        })
    }

    pub fn root_nodes(&self) -> impl Iterator<Item = UiNodeId> + '_ {
        self.roots
            .iter()
            .filter_map(|(region, id)| region.is_none().then_some(*id))
    }

    #[must_use]
    pub fn ordered_roots(&self) -> Vec<UiNodeId> {
        let mut ids: Vec<_> = self.roots.iter().map(|(_, id)| *id).collect();
        // Layers share rendering and hit-testing boundaries. z_index orders siblings
        // within a layer; an ordinary popup cannot cover a modal dialog.
        ids.sort_by_key(|id| {
            self.node(*id)
                .map(|node| {
                    let layer = match node.content {
                        UiContent::Dialog { .. } => 2,
                        UiContent::Popup { .. } => 1,
                        _ => 0,
                    };
                    (layer, node.z_index)
                })
                .unwrap_or_default()
        });
        ids
    }

    #[must_use]
    pub fn ordered_children(&self, id: UiNodeId) -> Vec<UiNodeId> {
        let mut ids = self.children(id).unwrap_or_default().to_vec();
        ids.sort_by_key(|id| self.node(*id).map(|node| node.z_index).unwrap_or_default());
        ids
    }

    #[must_use]
    pub fn paint_order(&self) -> Vec<UiNodeId> {
        let mut pending = self.ordered_roots();
        pending.reverse();
        let mut result = Vec::new();
        while let Some(id) = pending.pop() {
            if !self.node(id).is_some_and(|node| node.visible) {
                continue;
            }
            result.push(id);
            pending.extend(self.ordered_children(id).into_iter().rev());
        }
        result
    }

    #[must_use]
    pub fn top_popup(&self) -> Option<UiNodeId> {
        self.paint_order().into_iter().rev().find(|id| {
            matches!(
                self.node(*id).map(|node| &node.content),
                Some(UiContent::Popup { .. } | UiContent::Dialog { .. })
            )
        })
    }

    #[must_use]
    pub fn is_descendant(&self, mut id: UiNodeId, ancestor: UiNodeId) -> bool {
        loop {
            if id == ancestor {
                return true;
            }
            match self.parent(id) {
                Some(UiParent::Node(parent)) => id = parent,
                _ => return false,
            }
        }
    }

    /// Applies a UI command after validating the affected node and its tree relationships.
    ///
    /// # Errors
    /// Returns a tree error for missing or duplicate IDs, incompatible node kinds,
    /// invalid child positions, or invalid dialog relationships.
    pub fn apply(&mut self, command: UiCommand) -> Result<(), UiTreeError> {
        match command {
            UiCommand::SetEditorGenerated { id } => {
                let entry = self.entry_mut(id)?;
                if !matches!(entry.node.content, UiContent::Editor { .. }) {
                    return Err(UiTreeError::NotEditor(id));
                }
                entry.generated = true;
            }
            UiCommand::SetEditorLineNumbers { id, enabled } => {
                let entry = self.entry_mut(id)?;
                if !matches!(entry.node.content, UiContent::Editor { .. }) {
                    return Err(UiTreeError::NotEditor(id));
                }
                entry.line_numbers = enabled;
            }
            UiCommand::SetWheelTarget { id, enabled } => self.entry_mut(id)?.wheel_target = enabled,
            UiCommand::MoveChild { id, index } => {
                let parent = match self.parent(id).ok_or(UiTreeError::NodeNotFound(id))? {
                    UiParent::Node(parent) => parent,
                    _ => return Err(UiTreeError::CannotReorderRoot(id)),
                };
                let children = &mut self.entry_mut(parent)?.children;
                if index >= children.len() {
                    return Err(UiTreeError::InvalidChildIndex { parent, index });
                }
                let previous = children
                    .iter()
                    .position(|child| *child == id)
                    .ok_or(UiTreeError::NodeNotFound(id))?;
                let child = children.remove(previous);
                children.insert(index, child);
            }
            UiCommand::SetDialogInput { id, input } => {
                if !self.nodes.contains_key(&input) || !self.is_descendant(input, id) || input == id
                {
                    return Err(UiTreeError::NodeNotFound(input));
                }
                match &mut self.entry_mut(id)?.node.content {
                    UiContent::Dialog { input: current, .. } => *current = Some(input),
                    _ => return Err(UiTreeError::NotDialog(id)),
                }
            }
            UiCommand::SetDialogHeader {
                id,
                header,
                draggable,
            } => {
                let panel = match self.node(id).ok_or(UiTreeError::NodeNotFound(id))?.content {
                    UiContent::Dialog { panel, .. } => panel,
                    _ => return Err(UiTreeError::NotDialog(id)),
                };
                if header == panel
                    || !self.nodes.contains_key(&header)
                    || !self.is_descendant(header, panel)
                {
                    return Err(UiTreeError::InvalidDialogHeader(header));
                }
                if let UiContent::Dialog {
                    header: current,
                    draggable: enabled,
                    ..
                } = &mut self.entry_mut(id)?.node.content
                {
                    *current = Some(header);
                    *enabled = draggable;
                }
            }
            UiCommand::SetZIndex { id, z_index } => self.entry_mut(id)?.node.z_index = z_index,
            UiCommand::CloseDialog { id } => {
                if let Some(node) = self.node(id) {
                    if !matches!(node.content, UiContent::Dialog { .. }) {
                        return Err(UiTreeError::NotDialog(id));
                    }
                    self.remove(id)?;
                }
            }
            UiCommand::ClosePopup { id } => {
                if let Some(node) = self.node(id) {
                    if !matches!(node.content, UiContent::Popup { .. }) {
                        return Err(UiTreeError::NotPopup(id));
                    }
                    self.remove(id)?;
                }
            }
            UiCommand::Create { parent, node } => {
                self.create(parent, node)?;
            }

            UiCommand::SetContent { id, content } => {
                let entry = self.entry_mut(id)?;
                if matches!(content, UiContent::Dialog { .. }) && entry.parent != UiParent::Root {
                    return Err(UiTreeError::DialogRequiresRoot(id));
                }

                if !entry.children.is_empty() && !Self::is_container(&content) {
                    return Err(UiTreeError::ContainerHasChildren(id));
                }

                entry.node.content = content;
            }

            UiCommand::SetLayout { id, layout } => {
                self.entry_mut(id)?.node.layout = layout;
            }

            UiCommand::SetStyle { id, style } => {
                self.entry_mut(id)?.node.style = style;
            }

            UiCommand::SetVisible { id, visible } => {
                self.entry_mut(id)?.node.visible = visible;
            }

            UiCommand::Remove { id } => {
                self.remove(id)?;
            }
        }

        Ok(())
    }

    fn create(&mut self, parent: UiParent, node: UiNode) -> Result<(), UiTreeError> {
        let id = node.id;
        if matches!(node.content, UiContent::Dialog { .. }) && parent != UiParent::Root {
            return Err(UiTreeError::DialogRequiresRoot(id));
        }

        // Validate all inputs before mutating the tree.
        if self.nodes.contains_key(&id) {
            return Err(UiTreeError::DuplicateId(id));
        }

        if let UiParent::Node(parent_id) = parent {
            let parent_entry = self
                .nodes
                .get(&parent_id)
                .ok_or(UiTreeError::NodeNotFound(parent_id))?;

            if !Self::is_container(&parent_entry.node.content) {
                return Err(UiTreeError::ParentNotContainer(parent_id));
            }
        }

        self.nodes.insert(
            id,
            NodeEntry {
                generated: false,
                line_numbers: false,
                wheel_target: false,
                node,
                parent,
                children: Vec::new(),
            },
        );

        match parent {
            UiParent::Root => self.roots.push((None, id)),
            UiParent::Region(region) => {
                self.roots.push((Some(region), id));
            }

            UiParent::Node(parent_id) => {
                self.nodes
                    .get_mut(&parent_id)
                    .expect("parent was validated")
                    .children
                    .push(id);
            }
        }

        Ok(())
    }

    fn remove(&mut self, id: UiNodeId) -> Result<(), UiTreeError> {
        let parent = self
            .nodes
            .get(&id)
            .ok_or(UiTreeError::NodeNotFound(id))?
            .parent;

        // Detach the root of the subtree being removed.
        match parent {
            UiParent::Region(_) | UiParent::Root => {
                self.roots.retain(|(_, root_id)| *root_id != id);
            }

            UiParent::Node(parent_id) => {
                self.nodes
                    .get_mut(&parent_id)
                    .expect("tree parent must exist")
                    .children
                    .retain(|child_id| *child_id != id);
            }
        }

        // Remove the entire subtree iteratively instead of recursing.
        let mut pending = vec![id];

        while let Some(current_id) = pending.pop() {
            let entry = self
                .nodes
                .remove(&current_id)
                .expect("tree child must exist");

            pending.extend(entry.children);
        }

        Ok(())
    }

    fn entry_mut(&mut self, id: UiNodeId) -> Result<&mut NodeEntry, UiTreeError> {
        self.nodes.get_mut(&id).ok_or(UiTreeError::NodeNotFound(id))
    }

    fn is_container(content: &UiContent) -> bool {
        matches!(
            content,
            UiContent::Row
                | UiContent::MaskedRow
                | UiContent::Column
                | UiContent::Button { .. }
                | UiContent::DragButton { .. }
                | UiContent::Popup { .. }
                | UiContent::Dialog { .. }
        )
    }

    pub fn next_node_id(&self) -> Option<UiNodeId> {
        self.nodes
            .keys()
            .map(|id| id.0)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .map(UiNodeId)
    }
}
