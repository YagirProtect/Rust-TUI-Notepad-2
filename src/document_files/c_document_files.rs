use super::c_saved_document::SavedDocument;
use super::{DocumentOperation, DocumentOutcome, DocumentRequest, DocumentStatus};
use crate::contracts::{UiCommand, UiContent};
use crate::core::c_workspace::Workspace;
use crate::file_system::c_file_system::FileSystem;
use crate::platform::{FileDialog, FileDialogChoice};
use crate::tui::ui_tree::c_ui_tree::UiTree;
use std::collections::HashMap;
use std::io;
use std::path::PathBuf;

pub(crate) struct DocumentFiles {
    state_cache: HashMap<u64, DocumentStatus>,
    dialogs: Box<dyn FileDialog>,
    files: FileSystem,
    pub(super) saved: HashMap<u64, SavedDocument>,
}

impl DocumentFiles {
    pub(crate) fn document_infos(&self, workspace: &Workspace) -> Vec<super::DocumentInfo> {
        let mut infos: Vec<_> = workspace
            .documents()
            .map(|document| {
                let id = document.id();
                super::DocumentInfo {
                    document_id: id,
                    version: document.version(),
                    path: self
                        .saved
                        .get(&id)
                        .map(|saved| saved.path.to_string_lossy().into_owned()),
                    read_only: document.is_generated(),
                }
            })
            .collect();
        infos.sort_by_key(|info| info.document_id);
        infos
    }

    pub(crate) fn new(files: FileSystem, dialogs: Box<dyn FileDialog>) -> Self {
        Self {
            state_cache: HashMap::new(),
            dialogs,
            files,
            saved: HashMap::new(),
        }
    }

    pub(crate) fn view_state(
        &mut self,
        view: crate::contracts::UiNodeId,
        workspace: &Workspace,
        tree: &UiTree,
    ) -> Option<DocumentStatus> {
        let UiContent::Editor {
            document_id: Some(id),
        } = tree.node(view)?.content
        else {
            return None;
        };
        let document = workspace.document(id)?;
        if let Some(state) = self.state_cache.get(&id)
            && state.version == document.version()
        {
            return Some(state.clone());
        }
        let state = self.document_status(document, DocumentOutcome::Ready);
        self.state_cache.insert(id, state.clone());
        Some(state)
    }

    pub(crate) fn retain_state_cache(&mut self, workspace: &Workspace) {
        self.state_cache
            .retain(|id, _| workspace.document(*id).is_some());
    }

    pub(crate) fn process(
        &mut self,
        request: &DocumentRequest,
        workspace: &mut Workspace,
        tree: &mut UiTree,
    ) -> io::Result<DocumentStatus> {
        match &request.operation {
            DocumentOperation::InspectExit => return Ok(self.inspect_exit(workspace)),
            DocumentOperation::Exit { documents } => {
                return self.confirm_exit(workspace, documents);
            }
            DocumentOperation::SaveForExit {
                document_id,
                version,
                path,
            } => return self.save_for_exit(workspace, *document_id, *version, path.as_deref()),
            _ => {}
        }
        let Some(UiContent::Editor {
            document_id: Some(id),
        }) = tree.node(request.editor).map(|node| &node.content)
        else {
            return Err(io::Error::other("Editor is no longer available"));
        };
        let id = *id;
        let document = workspace
            .document(id)
            .ok_or_else(|| io::Error::other("Document is closed"))?;
        if document.is_generated()
            && !matches!(
                request.operation,
                DocumentOperation::Inspect | DocumentOperation::Close { .. }
            )
        {
            return Err(io::Error::other(
                "Generated output cannot be saved or replaced with a file",
            ));
        }
        let dirty = !document.is_generated()
            && match self.saved.get(&id) {
                Some(saved) => document.text() != saved.text,
                None => document.text().len() != 1 || !document.text()[0].is_empty(),
            };
        if let DocumentOperation::Save {
            document_id,
            version,
            save_as,
            path,
        } = &request.operation
        {
            if id != *document_id || document.version() != *version {
                return Err(io::Error::other(
                    "Document changed while awaiting confirmation. Please retry the operation.",
                ));
            }
            let outcome = self.save_document(document, path.as_deref(), *save_as)?;
            return Ok(DocumentStatus {
                documents: Vec::new(),
                document_id: id,
                version: document.version(),
                dirty: if matches!(outcome, DocumentOutcome::Ready) {
                    false
                } else {
                    dirty
                },
                path: self
                    .saved
                    .get(&id)
                    .map(|saved| saved.path.to_string_lossy().into_owned()),
                outcome,
            });
        }
        if let DocumentOperation::Close {
            document_id,
            version,
            save,
            path,
        }
        | DocumentOperation::New {
            document_id,
            version,
            save,
            path,
        }
        | DocumentOperation::Open {
            document_id,
            version,
            save,
            path,
            ..
        } = &request.operation
        {
            if id != *document_id || (!document.is_generated() && document.version() != *version) {
                return Err(io::Error::other(
                    "Document changed while awaiting confirmation. Please retry the operation.",
                ));
            }
            if *save {
                let outcome = self.save_document(document, path.as_deref(), false)?;
                if !matches!(outcome, DocumentOutcome::Ready) {
                    return Ok(DocumentStatus {
                        documents: Vec::new(),
                        document_id: id,
                        version: document.version(),
                        dirty,
                        path: self
                            .saved
                            .get(&id)
                            .map(|saved| saved.path.to_string_lossy().into_owned()),
                        outcome,
                    });
                }
            }
            if matches!(request.operation, DocumentOperation::Close { .. }) {
                let version = document.version();
                tree.apply(UiCommand::Remove { id: request.editor })
                    .map_err(io::Error::other)?;
                self.close_if_unreferenced(id, workspace, tree);
                return Ok(DocumentStatus {
                    documents: Vec::new(),
                    document_id: id,
                    version,
                    dirty: false,
                    path: None,
                    outcome: DocumentOutcome::Closed,
                });
            }
            let opened = if let DocumentOperation::Open { open_path, .. } = &request.operation {
                let selected = match open_path {
                    Some(path) => FileDialogChoice::Selected(PathBuf::from(path)),
                    None => self.dialogs.choose_open_path(),
                };
                match selected {
                    FileDialogChoice::Selected(path) => {
                        let text = self.files.load_text(&path).map_err(|error| {
                            io::Error::new(error.kind(), format!("{}: {error}", path.display()))
                        })?;
                        Some((path, text))
                    }
                    other => {
                        return Ok(DocumentStatus {
                            documents: Vec::new(),
                            document_id: id,
                            version: document.version(),
                            dirty: if *save { false } else { dirty },
                            path: self
                                .saved
                                .get(&id)
                                .map(|saved| saved.path.to_string_lossy().into_owned()),
                            outcome: match other {
                                FileDialogChoice::Unavailable => DocumentOutcome::NeedsOpenPath,
                                _ => DocumentOutcome::Cancelled,
                            },
                        });
                    }
                }
            } else {
                None
            };
            let new_id = match &opened {
                Some((_, text)) => workspace.create_document_with_text(text),
                None => workspace.create_document(),
            };
            if let Err(error) = tree.apply(UiCommand::SetContent {
                id: request.editor,
                content: UiContent::Editor {
                    document_id: Some(new_id),
                },
            }) {
                workspace.close_document(new_id);
                return Err(io::Error::other(error));
            }
            if let Some((path, _)) = opened
                && let Some(document) = workspace.document(new_id)
            {
                self.saved.insert(
                    new_id,
                    SavedDocument {
                        path,
                        text: document.text().to_vec(),
                    },
                );
            }
            self.close_if_unreferenced(id, workspace, tree);
            return Ok(DocumentStatus {
                documents: Vec::new(),
                outcome: DocumentOutcome::Ready,
                document_id: new_id,
                version: 0,
                dirty: false,
                path: self
                    .saved
                    .get(&new_id)
                    .map(|saved| saved.path.to_string_lossy().into_owned()),
            });
        }
        let saved = self.saved.get(&id);
        Ok(DocumentStatus {
            documents: Vec::new(),
            outcome: DocumentOutcome::Ready,
            document_id: id,
            version: document.version(),
            dirty,
            path: saved.map(|saved| saved.path.to_string_lossy().into_owned()),
        })
    }
    fn close_if_unreferenced(&mut self, id: u64, workspace: &mut Workspace, tree: &UiTree) {
        let has_views = tree.nodes().any(|node| {
            matches!(node.content, UiContent::Editor { document_id: Some(other) } if other == id)
        });
        if !has_views {
            workspace.close_document(id);
            self.saved.remove(&id);
            self.state_cache.remove(&id);
        }
    }

    // One write path for explicit Save/Save As and saving before New/Open.
    pub(super) fn save_document(
        &mut self,
        document: &crate::core::document::c_document::Document,
        path: Option<&str>,
        save_as: bool,
    ) -> io::Result<DocumentOutcome> {
        if document.is_generated() {
            return Err(io::Error::other("Generated output cannot be saved"));
        }
        let id = document.id();
        let known = self
            .saved
            .get(&id)
            .filter(|_| !save_as)
            .map(|saved| saved.path.clone());
        let destination = known.clone().or_else(|| path.map(PathBuf::from));
        let (destination, native_selection) = match destination {
            Some(path) => (path, false),
            None => match self.dialogs.choose_save_path() {
                FileDialogChoice::Selected(path) => (path, true),
                FileDialogChoice::Cancelled => return Ok(DocumentOutcome::Cancelled),
                FileDialogChoice::Unavailable => return Ok(DocumentOutcome::NeedsPath),
            },
        };
        let text = document.text().join("\n");
        if native_selection || known.is_some() {
            self.files.save_text(&destination, &text)?;
        } else {
            // Manual fallback paths have no overwrite confirmation.
            self.files.save_new_text(&destination, &text)?;
        }
        // Change the binding and saved snapshot only after the write succeeds.
        self.saved.insert(
            id,
            SavedDocument {
                path: destination,
                text: document.text().to_vec(),
            },
        );
        self.state_cache.remove(&id);
        Ok(DocumentOutcome::Ready)
    }
}
