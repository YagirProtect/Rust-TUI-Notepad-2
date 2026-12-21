use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};

use super::EditorControl;
use crate::contracts::UiNodeId;
use crate::core::c_workspace::Workspace;
use crate::core::document::c_document_changed_data::DocumentChangedData;
use crate::events::event::SubscriptionId;

// Binds UI nodes to core views. Workspace owns the documents.
pub(crate) struct EditorControls {
    pub(super) editors: HashMap<UiNodeId, EditorControl>,
    pub(super) focused_editor: Option<UiNodeId>,
    pub(super) dragging_editor: Option<UiNodeId>,
    pub(super) dragging_word: Option<std::ops::Range<usize>>,
    pub(super) clicks: crate::tui::c_click_tracker::ClickTracker,
    pub(super) subscriptions: HashMap<u64, SubscriptionId>,
    pub(super) document_change_sender: Sender<DocumentChangedData>,
    pub(super) document_changes: Receiver<DocumentChangedData>,
    pub(super) document_extents: HashMap<u64, (u64, crate::contracts::ScrollExtent)>,
    pub(super) active_state_cache: Option<super::EditorState>,
    pub(super) decorations:
        HashMap<(u64, UiNodeId), super::c_document_decorations::DocumentDecorations>,
}

impl EditorControls {
    pub(crate) fn new() -> Self {
        let (document_change_sender, document_changes) = mpsc::channel();
        Self {
            editors: HashMap::new(),
            focused_editor: None,
            dragging_editor: None,
            dragging_word: None,
            clicks: Default::default(),
            subscriptions: HashMap::new(),
            document_change_sender,
            document_changes,
            document_extents: HashMap::new(),
            active_state_cache: None,
            decorations: HashMap::new(),
        }
    }

    pub(crate) fn process_document_changes(&mut self) -> bool {
        let mut changed = false;
        while let Ok(change) = self.document_changes.try_recv() {
            if !self.subscriptions.contains_key(&change.doc_id) {
                continue;
            }
            for editor in self.editors.values_mut() {
                editor.view.apply_document_change(&change);
            }
            changed = true;
            self.dragging_word = None;
            self.clicks.reset();
        }
        changed
    }

    pub(crate) fn cancel_drag(&mut self) {
        self.dragging_editor = None;
        self.dragging_word = None;
        self.clicks.reset();
    }

    pub(crate) fn shutdown(&mut self, workspace: &mut Workspace) {
        for (id, subscription) in self.subscriptions.drain() {
            if let Some(document) = workspace.document_mut(id) {
                document.unsubscribe_document_changed(subscription);
            }
        }
        self.editors.clear();
        self.document_extents.clear();
        self.active_state_cache = None;
        self.decorations.clear();
        self.focused_editor = None;
        self.dragging_editor = None;
        self.dragging_word = None;
        self.clicks.reset();
        while self.document_changes.try_recv().is_ok() {}
    }
}
