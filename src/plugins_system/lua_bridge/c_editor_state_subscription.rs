use super::c_published_editor_state::PublishedEditorState;

pub(super) struct EditorStateSubscription {
    pub callback: mlua::RegistryKey,
    // The outer None means the subscriber has not received its initial state yet.
    pub last: Option<PublishedEditorState>,
}
