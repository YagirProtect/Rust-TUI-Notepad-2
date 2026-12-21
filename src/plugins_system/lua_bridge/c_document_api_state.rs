use super::c_document_api_checkpoint::DocumentApiCheckpoint;
use super::c_document_read_request::DocumentReadRequest;
use super::c_documents_subscription::DocumentsSubscription;
use crate::contracts::UiNodeId;
use crate::editor_controls::DecorationUpdate;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
/// Owner-scoped document queues and callbacks. IDs remain monotonic across rollback,
/// so a handle leaked by a failed callback cannot later refer to an unrelated request.
pub(super) struct DocumentApiState {
    pub searches: Vec<super::DocumentSearchRequest>,
    pub selections: Vec<crate::editor_controls::SelectionRequest>,
    pub replacements: Vec<crate::editor_controls::ReplaceRequest>,
    pub watchers: HashMap<UiNodeId, DocumentsSubscription>,
    pub reads: Vec<DocumentReadRequest>,
    pub callbacks: HashMap<u64, (UiNodeId, mlua::RegistryKey)>,
    pub decorations: Vec<DecorationUpdate>,
}

impl DocumentApiState {
    pub fn checkpoint(&self) -> DocumentApiCheckpoint {
        DocumentApiCheckpoint {
            reads: self.reads.len(),
            decorations: self.decorations.len(),
            searches: self.searches.len(),
            selections: self.selections.len(),
            replacements: self.replacements.len(),
        }
    }

    pub fn retain(&mut self, alive: &HashSet<UiNodeId>) {
        self.watchers.retain(|id, _| alive.contains(id));
        self.callbacks.retain(|_, (id, _)| alive.contains(id));
        self.searches
            .retain(|request| self.callbacks.contains_key(&request.token));
        self.replacements
            .retain(|request| self.callbacks.contains_key(&request.token));
        self.selections
            .retain(|request| alive.contains(&request.owner));
        self.reads
            .retain(|read| self.callbacks.contains_key(&read.token));
        self.decorations
            .retain(|update| alive.contains(&update.owner));
    }

    pub fn rollback(&mut self, first_new_id: u64, checkpoint: DocumentApiCheckpoint) {
        self.searches.truncate(checkpoint.searches);
        self.selections.truncate(checkpoint.selections);
        self.replacements.truncate(checkpoint.replacements);
        self.watchers.retain(|id, _| id.0 < first_new_id);
        self.callbacks.retain(|token, _| *token < first_new_id);
        self.reads.truncate(checkpoint.reads);
        self.decorations.truncate(checkpoint.decorations);
    }
}
