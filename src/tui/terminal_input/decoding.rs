use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers, MouseButton, MouseEvent,
    MouseEventKind,
};
use qwertty::event::{
    FocusState, Key, Modifiers, MouseButton as Button, MouseEventKind as MouseKind, ScrollDirection,
};

use super::{TerminalDecoder, TerminalInputEvent};

impl TerminalDecoder {
    pub(super) fn convert(&mut self, events: Vec<qwertty::Event>) -> Vec<TerminalInputEvent> {
        events
            .into_iter()
            .filter_map(|event| match event {
                qwertty::Event::Key(key) if self.legacy_alt => {
                    self.legacy_alt = false;
                    let mut event = convert_key(key)?;
                    if let Event::Key(key) = &mut event.event {
                        key.modifiers.insert(KeyModifiers::ALT);
                    }
                    Some(event)
                }
                qwertty::Event::Key(key) if self.legacy_ss3 => {
                    self.legacy_ss3 = false;
                    let code = match key.key() {
                        Key::Char('P') => KeyCode::F(1),
                        Key::Char('Q') => KeyCode::F(2),
                        Key::Char('R') => KeyCode::F(3),
                        Key::Char('S') => KeyCode::F(4),
                        Key::Char('A') => KeyCode::Up,
                        Key::Char('B') => KeyCode::Down,
                        Key::Char('C') => KeyCode::Right,
                        Key::Char('D') => KeyCode::Left,
                        Key::Char('H') => KeyCode::Home,
                        Key::Char('F') => KeyCode::End,
                        _ => return None,
                    };
                    Some(Event::Key(KeyEvent::new(code, KeyModifiers::NONE)).into())
                }
                qwertty::Event::Key(key) => convert_key(key),
                qwertty::Event::Mouse(mouse) => {
                    let button = match mouse.button() {
                        Button::Left => Some(MouseButton::Left),
                        Button::Middle => Some(MouseButton::Middle),
                        Button::Right => Some(MouseButton::Right),
                        _ => None,
                    };
                    let kind = match mouse.kind() {
                        MouseKind::Press => MouseEventKind::Down(button?),
                        MouseKind::Release => MouseEventKind::Up(button?),
                        MouseKind::Moved => button
                            .map(MouseEventKind::Drag)
                            .unwrap_or(MouseEventKind::Moved),
                        MouseKind::Scroll(ScrollDirection::Up) => MouseEventKind::ScrollUp,
                        MouseKind::Scroll(ScrollDirection::Down) => MouseEventKind::ScrollDown,
                        MouseKind::Scroll(ScrollDirection::Left) => MouseEventKind::ScrollLeft,
                        MouseKind::Scroll(ScrollDirection::Right) => MouseEventKind::ScrollRight,
                        _ => return None,
                    };
                    Some(
                        Event::Mouse(MouseEvent {
                            kind,
                            column: mouse.column().saturating_sub(1),
                            row: mouse.row().saturating_sub(1),
                            modifiers: modifiers(mouse.modifiers()),
                        })
                        .into(),
                    )
                }
                qwertty::Event::Focus(focus) => match focus.state() {
                    FocusState::Gained => Some(Event::FocusGained.into()),
                    FocusState::Lost => Some(Event::FocusLost.into()),
                    _ => None,
                },
                qwertty::Event::Resize(resize) => {
                    Some(Event::Resize(resize.cells().columns(), resize.cells().rows()).into())
                }
                qwertty::Event::Paste(paste) => {
                    if paste.is_first() {
                        self.paste.clear();
                    }
                    self.paste.extend_from_slice(paste.data());
                    paste.is_final().then(|| {
                        let bytes = std::mem::take(&mut self.paste);
                        Event::Paste(String::from_utf8_lossy(&bytes).into_owned()).into()
                    })
                }
                qwertty::Event::Syntax(token) => {
                    // ESC followed by UTF-8 is a legacy Alt+character event. The parser
                    // keeps ESC separate and adds Alt to the next text key event.
                    if token.as_bytes() == b"\x1b" {
                        self.legacy_alt = true;
                        return None;
                    }
                    if token.as_bytes() == b"\x1bO" {
                        self.legacy_ss3 = true;
                        return None;
                    }
                    legacy_escape(token)
                }
                _ => None,
            })
            .collect()
    }
}

fn convert_key(key: qwertty::KeyEvent) -> Option<TerminalInputEvent> {
    let mut mods = modifiers(key.modifiers());
    let code = match key.key() {
        Key::Char(ch) => {
            if key.text().is_some() && mods.is_empty() && ch.is_uppercase() {
                mods.insert(KeyModifiers::SHIFT);
            }
            // CSI u reports the unshifted key separately from text and the Shift modifier.
            // For ordinary input, return the character the user actually typed.
            KeyCode::Char(
                key.shifted_key()
                    .filter(|_| mods.contains(KeyModifiers::SHIFT))
                    .unwrap_or(ch),
            )
        }
        Key::Enter | Key::Control(10) => KeyCode::Enter,
        Key::Tab if mods.contains(KeyModifiers::SHIFT) => KeyCode::BackTab,
        Key::Tab => KeyCode::Tab,
        Key::Backspace => KeyCode::Backspace,
        Key::Escape => KeyCode::Esc,
        Key::Up => KeyCode::Up,
        Key::Down => KeyCode::Down,
        Key::Left => KeyCode::Left,
        Key::Right => KeyCode::Right,
        Key::Home => KeyCode::Home,
        Key::End => KeyCode::End,
        Key::PageUp => KeyCode::PageUp,
        Key::PageDown => KeyCode::PageDown,
        Key::Insert => KeyCode::Insert,
        Key::Delete => KeyCode::Delete,
        Key::Function(n) => KeyCode::F(n),
        Key::Control(code) => {
            mods.insert(KeyModifiers::CONTROL);
            KeyCode::Char(match code {
                0 => ' ',
                1..=26 => (b'a' + code - 1) as char,
                28..=31 => (b'\\' + code - 28) as char,
                _ => return None,
            })
        }
        _ => return None,
    };
    let kind = match key.kind() {
        qwertty::KeyEventKind::Press => KeyEventKind::Press,
        qwertty::KeyEventKind::Repeat => KeyEventKind::Repeat,
        qwertty::KeyEventKind::Release => KeyEventKind::Release,
        _ => return None,
    };
    let mut state = KeyEventState::NONE;
    if key.modifiers().contains(Modifiers::CAPS_LOCK) {
        state.insert(KeyEventState::CAPS_LOCK);
    }
    if key.modifiers().contains(Modifiers::NUM_LOCK) {
        state.insert(KeyEventState::NUM_LOCK);
    }
    Some(TerminalInputEvent {
        event: Event::Key(KeyEvent::new_with_kind_and_state(code, mods, kind, state)),
        base_layout_key: key.base_layout_key(),
    })
}

fn modifiers(mods: Modifiers) -> KeyModifiers {
    let mut result = KeyModifiers::NONE;
    for (source, target) in [
        (Modifiers::SHIFT, KeyModifiers::SHIFT),
        (Modifiers::ALT, KeyModifiers::ALT),
        (Modifiers::CTRL, KeyModifiers::CONTROL),
        (Modifiers::SUPER, KeyModifiers::SUPER),
        (Modifiers::HYPER, KeyModifiers::HYPER),
        (Modifiers::META, KeyModifiers::META),
    ] {
        if mods.contains(source) {
            result.insert(target);
        }
    }
    result
}

fn legacy_escape(token: qwertty::SyntaxToken) -> Option<TerminalInputEvent> {
    // CAN/SUB mean Ctrl+X/Ctrl+Z when received individually in the ground state.
    // Do not replay them from inside a malformed control sequence.
    if let [code @ (0x18 | 0x1a)] = token.as_bytes() {
        return convert_key(qwertty::KeyEvent::new(Key::Control(*code)));
    }
    if let [0x1b, code @ (0x18 | 0x1a)] = token.as_bytes() {
        let mut event = convert_key(qwertty::KeyEvent::new(Key::Control(*code)))?;
        if let Event::Key(key) = &mut event.event {
            key.modifiers.insert(KeyModifiers::ALT);
        }
        return Some(event);
    }
    let qwertty::SyntaxToken::Esc(escape) = token else {
        return None;
    };
    match escape.as_bytes() {
        [0x1b, ch] if ch.is_ascii_graphic() => Some(alt_key(*ch as char)),
        _ => None,
    }
}

pub(super) fn alt_key(ch: char) -> TerminalInputEvent {
    let mut modifiers = KeyModifiers::ALT;
    if ch.is_uppercase() {
        modifiers.insert(KeyModifiers::SHIFT);
    }
    Event::Key(KeyEvent::new(KeyCode::Char(ch), modifiers)).into()
}
