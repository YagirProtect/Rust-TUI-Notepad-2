#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Key {
    Char(char),
    Enter,
    Escape,
    Tab,
    Backspace,
    Delete,
    Insert,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Function(u8),
}

impl Key {
    pub(crate) fn character(ch: char) -> Self {
        // The Shift modifier is independent of the key character's case.
        let mut lower = ch.to_lowercase();
        Self::Char(match (lower.next(), lower.next()) {
            (Some(first), None) => first,
            _ => ch,
        })
    }
}
