use crate::contracts::{Key, KeyChord};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

// Exact shortcuts take precedence over layout-derived alternatives.
// Preserve the original KeyEvent for text input and selection.
pub(crate) fn key_chords_with_base(
    event: KeyEvent,
    base_layout_key: Option<char>,
) -> impl Iterator<Item = KeyChord> {
    let exact = key_chord(event);
    let fallback = exact.as_ref().and_then(|chord| {
        if !(chord.control || chord.alt || chord.super_key) {
            return None;
        }
        let Key::Char(ch) = chord.key else {
            return None;
        };
        let key = base_layout_key
            .filter(|ch| !ch.is_control())
            .or_else(|| crate::platform::keyboard::shortcut_char(ch))?;
        let mut fallback = chord.clone();
        fallback.key = Key::character(key);
        (fallback != *chord).then_some(fallback)
    });
    [exact, fallback].into_iter().flatten()
}

pub(crate) fn key_chord(event: KeyEvent) -> Option<KeyChord> {
    if event
        .modifiers
        .intersects(KeyModifiers::HYPER | KeyModifiers::META)
    {
        return None;
    }
    let key = match event.code {
        KeyCode::Char(ch) => Key::character(ch),
        KeyCode::Enter => Key::Enter,
        KeyCode::Esc => Key::Escape,
        KeyCode::Tab | KeyCode::BackTab => Key::Tab,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Delete => Key::Delete,
        KeyCode::Insert => Key::Insert,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::F(number) => Key::Function(number),
        _ => return None,
    };
    Some(KeyChord {
        key,
        control: event.modifiers.contains(KeyModifiers::CONTROL),
        alt: event.modifiers.contains(KeyModifiers::ALT),
        shift: event.code == KeyCode::BackTab || event.modifiers.contains(KeyModifiers::SHIFT),
        super_key: event.modifiers.contains(KeyModifiers::SUPER),
    })
}
