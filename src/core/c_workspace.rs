use crate::core::document::c_document::Document;
use std::collections::HashMap;

pub struct Workspace {
    documents: HashMap<u64, Document>,
}
impl Workspace {
    #[must_use]
    pub fn new() -> Self {
        Self {
            documents: HashMap::new(),
        }
    }

    pub fn create_document(&mut self) -> u64 {
        self.create_document_with_text("")
    }

    pub fn create_generated_document(&mut self) -> u64 {
        let document = Document::new_generated();
        let id = document.id();
        self.documents.insert(id, document);
        id
    }

    pub fn create_document_with_text(&mut self, text: &str) -> u64 {
        let doc = Document::from_text(text);
        let id = doc.id();
        self.documents.insert(id, doc);

        id
    }

    pub fn close_document(&mut self, id: u64) -> Option<Document> {
        self.documents.remove(&id)
    }

    #[must_use]
    pub fn document(&self, id: u64) -> Option<&Document> {
        self.documents.get(&id)
    }
    pub fn documents(&self) -> impl Iterator<Item = &Document> {
        self.documents.values()
    }

    pub fn document_mut(&mut self, id: u64) -> Option<&mut Document> {
        self.documents.get_mut(&id)
    }
}

impl Default for Workspace {
    fn default() -> Self {
        Self::new()
    }
}
