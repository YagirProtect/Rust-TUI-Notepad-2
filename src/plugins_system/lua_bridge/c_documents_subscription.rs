use crate::document_files::DocumentInfo;
use std::collections::BTreeMap;

pub(super) struct DocumentsSubscription {
    pub callback: mlua::RegistryKey,
    pub last: BTreeMap<u64, DocumentInfo>,
}
