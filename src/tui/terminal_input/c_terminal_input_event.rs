use crossterm::event::Event;

// Keyboard metadata belongs only to terminal input handling.
// Core and Lua continue using commands rather than terminal protocols.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TerminalInputEvent {
    pub(crate) event: Event,
    pub(crate) base_layout_key: Option<char>,
}

impl From<Event> for TerminalInputEvent {
    fn from(event: Event) -> Self {
        Self {
            event,
            base_layout_key: None,
        }
    }
}
