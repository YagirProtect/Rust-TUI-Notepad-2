use crate::contracts::UiEvent;

#[derive(Default)]
pub(crate) struct PopupEventResult {
    pub(crate) consumed: bool,
    pub(crate) closed: bool,
    pub(crate) action: Option<UiEvent>,
}
