use std::io;
use std::str::FromStr;

use super::Key;

// Independent of crossterm events; Rust and Lua use the same representation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct KeyChord {
    pub(crate) key: Key,
    pub(crate) control: bool,
    pub(crate) alt: bool,
    pub(crate) shift: bool,
    pub(crate) super_key: bool,
}

impl FromStr for KeyChord {
    type Err = io::Error;

    fn from_str(value: &str) -> io::Result<Self> {
        let mut chord = Self {
            key: Key::Enter,
            control: false,
            alt: false,
            shift: false,
            super_key: false,
        };
        let invalid = || io::Error::other(format!("Invalid shortcut: {value}"));
        let mut parts = value.rsplit('+').map(str::trim);
        let key = parts
            .next()
            .filter(|key| !key.is_empty())
            .ok_or_else(invalid)?
            .to_ascii_lowercase();
        for modifier in parts.rev() {
            let flag = match modifier.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => &mut chord.control,
                "alt" => &mut chord.alt,
                "shift" => &mut chord.shift,
                "super" | "cmd" => &mut chord.super_key,
                _ => return Err(invalid()),
            };
            if *flag {
                return Err(invalid());
            }
            *flag = true;
        }
        chord.key = match key.as_str() {
            "enter" | "return" => Key::Enter,
            "esc" | "escape" => Key::Escape,
            "tab" => Key::Tab,
            "backspace" => Key::Backspace,
            "delete" | "del" => Key::Delete,
            "insert" | "ins" => Key::Insert,
            "left" => Key::Left,
            "right" => Key::Right,
            "up" => Key::Up,
            "down" => Key::Down,
            "home" => Key::Home,
            "end" => Key::End,
            "pageup" => Key::PageUp,
            "pagedown" => Key::PageDown,
            "space" => Key::Char(' '),
            "plus" => Key::Char('+'),
            _ => {
                let mut characters = key.chars();
                if let (Some(character), None) = (characters.next(), characters.next()) {
                    chord.key = Key::character(character);
                    return Ok(chord);
                }
                let number = key
                    .strip_prefix('f')
                    .and_then(|n| n.parse::<u8>().ok())
                    .filter(|n| (1..=24).contains(n))
                    .ok_or_else(invalid)?;
                Key::Function(number)
            }
        };
        Ok(chord)
    }
}
