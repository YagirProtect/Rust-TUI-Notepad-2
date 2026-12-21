pub(super) struct DocumentStateSubscription {
    pub callback: mlua::RegistryKey,
    pub last: Option<crate::document_files::DocumentStatus>,
}
