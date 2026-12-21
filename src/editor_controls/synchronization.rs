use std::collections::{HashMap, HashSet};

use super::{EditorControl, EditorControls};
use crate::contracts::{UiCommand, UiContent, UiRegion};
use crate::core::c_workspace::Workspace;
use crate::tui::ui_tree::c_ui_tree::UiTree;

impl EditorControls {
    pub(crate) fn sync(&mut self, ui_tree: &mut UiTree, workspace: &mut Workspace) {
        // New views must not receive edits that occurred before their creation.
        self.process_document_changes();
        let mut pending = Vec::new();
        for region in [
            UiRegion::Top,
            UiRegion::Bottom,
            UiRegion::Left,
            UiRegion::Right,
            UiRegion::Center,
        ] {
            pending.extend(ui_tree.roots(region));
        }
        let mut nodes = HashMap::new();
        while let Some(id) = pending.pop() {
            if let Some(node) = ui_tree.node(id) {
                if let UiContent::Editor { document_id } = node.content {
                    nodes.insert(id, document_id);
                }
                pending.extend(ui_tree.children(id).unwrap_or(&[]));
            }
        }
        // Validate bindings by ID instead of scanning the full node list for every editor.
        let generated: HashSet<_> = self
            .editors
            .values()
            .filter_map(|state| {
                let id = state.view.document_id();
                workspace
                    .document(id)
                    .filter(|doc| doc.is_generated())
                    .map(|_| id)
            })
            .collect();
        self.editors.retain(|id, state| {
            workspace.document(state.view.document_id()).is_some()
                && nodes.get(id).is_some_and(|requested| {
                    requested.is_none_or(|doc| doc == state.view.document_id())
                })
        });
        if self
            .focused_editor
            .is_some_and(|id| !self.editors.contains_key(&id))
        {
            self.focused_editor = None;
        }
        if self
            .dragging_editor
            .is_some_and(|id| !self.editors.contains_key(&id))
        {
            self.dragging_editor = None;
        }

        let mut nodes: Vec<_> = nodes.into_iter().collect();
        nodes.sort_by_key(|(id, _)| id.0);
        for (id, requested) in nodes {
            let line_numbers = ui_tree.editor_line_numbers(id);
            if let Some(editor) = self.editors.get_mut(&id) {
                if editor.line_numbers != line_numbers {
                    editor.line_numbers = line_numbers;
                    editor.follow_cursor = true;
                }
                continue;
            }
            let document_id = match requested {
                Some(document_id) if workspace.document(document_id).is_some() => document_id,
                Some(document_id) => {
                    let _ = yaglog::Logger::log_error_with(
                        "Editor",
                        format_args!("Unknown document: {document_id}"),
                    );
                    continue;
                }
                None if ui_tree.editor_generated(id) => workspace.create_generated_document(),
                None => workspace.create_document(),
            };
            if requested.is_none()
                && let Err(error) = ui_tree.apply(UiCommand::SetContent {
                    id,
                    content: UiContent::Editor {
                        document_id: Some(document_id),
                    },
                })
            {
                workspace.close_document(document_id);
                let _ = yaglog::Logger::log_error_with("Editor binding", error);
                continue;
            }
            let mut editor = EditorControl::new(document_id);
            editor.line_numbers = line_numbers;
            self.editors.insert(id, editor);
            if self.focused_editor.is_none() {
                self.focused_editor = Some(id);
            }
        }

        for id in generated {
            if !self
                .editors
                .values()
                .any(|editor| editor.view.document_id() == id)
            {
                workspace.close_document(id);
            }
        }
        let visible: Vec<_> = ui_tree
            .paint_order()
            .into_iter()
            .filter(|id| self.editors.contains_key(id))
            .collect();
        if self.focused_editor.is_none_or(|id| !visible.contains(&id)) {
            self.focused_editor = visible.first().copied();
            self.dragging_editor = None;
        }
        let active: HashSet<_> = self
            .editors
            .values()
            .map(|editor| editor.view.document_id())
            .collect();
        self.subscriptions.retain(|id, subscription| {
            if active.contains(id) {
                return true;
            }
            if let Some(document) = workspace.document_mut(*id) {
                document.unsubscribe_document_changed(*subscription);
            }
            false
        });
        for id in active {
            if self.subscriptions.contains_key(&id) {
                continue;
            }
            let sender = self.document_change_sender.clone();
            let Some(document) = workspace.document_mut(id) else {
                continue;
            };
            let subscription = document.subscribe_document_changed(move |change| {
                let _ = sender.send(change.clone());
            });
            self.subscriptions.insert(id, subscription);
        }
        self.decorations.retain(|(doc, owner), _| {
            workspace.document(*doc).is_some() && ui_tree.node(*owner).is_some()
        });
    }
}
