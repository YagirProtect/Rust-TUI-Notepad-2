use super::{DocumentFiles, DocumentOutcome, DocumentStatus};
use crate::core::c_workspace::Workspace;
use std::io;

impl DocumentFiles {
    pub(super) fn inspect_exit(&self, workspace: &Workspace) -> DocumentStatus {
        let mut documents: Vec<_> = workspace
            .documents()
            .filter(|doc| !doc.is_generated())
            .map(|doc| self.document_status(doc, DocumentOutcome::Ready))
            .collect();
        documents.sort_by_key(|doc| doc.document_id);
        DocumentStatus {
            documents,
            document_id: 0,
            version: 0,
            dirty: false,
            path: None,
            outcome: DocumentOutcome::Ready,
        }
    }

    pub(super) fn confirm_exit(
        &self,
        workspace: &Workspace,
        versions: &[(u64, u64)],
    ) -> io::Result<DocumentStatus> {
        let mut actual: Vec<_> = workspace
            .documents()
            .filter(|doc| !doc.is_generated())
            .map(|doc| (doc.id(), doc.version()))
            .collect();
        let mut expected = versions.to_vec();
        actual.sort_unstable();
        expected.sort_unstable();
        if actual != expected {
            return Err(io::Error::other(
                "Documents changed while awaiting confirmation. Please choose Exit again.",
            ));
        }
        Ok(DocumentStatus {
            documents: Vec::new(),
            document_id: 0,
            version: 0,
            dirty: false,
            path: None,
            outcome: DocumentOutcome::ExitReady,
        })
    }

    pub(super) fn save_for_exit(
        &mut self,
        workspace: &Workspace,
        id: u64,
        version: u64,
        path: Option<&str>,
    ) -> io::Result<DocumentStatus> {
        let document = workspace
            .document(id)
            .ok_or_else(|| io::Error::other("Document is closed"))?;
        if document.version() != version {
            return Err(io::Error::other(
                "Document changed while awaiting confirmation. Please choose Exit again.",
            ));
        }
        let outcome = self.save_document(document, path, false)?;
        Ok(self.document_status(document, outcome))
    }

    pub(super) fn document_status(
        &self,
        document: &crate::core::document::c_document::Document,
        outcome: DocumentOutcome,
    ) -> DocumentStatus {
        let saved = self.saved.get(&document.id());
        let dirty = !document.is_generated()
            && match saved {
                Some(saved) => document.text() != saved.text,
                None => document.char_count() != 0,
            };
        DocumentStatus {
            documents: Vec::new(),
            document_id: document.id(),
            version: document.version(),
            dirty,
            path: saved.map(|saved| saved.path.to_string_lossy().into_owned()),
            outcome,
        }
    }
}
