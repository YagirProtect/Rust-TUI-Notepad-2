#[derive(Clone)]
pub(super) struct KeyBinding {
    pub(super) id: u64,
    pub(super) command: String,
    pub(super) repeat: bool,
}
