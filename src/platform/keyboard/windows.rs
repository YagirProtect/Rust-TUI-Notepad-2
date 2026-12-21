use std::ptr;

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardLayout, GetKeyboardLayoutList, HKL, VkKeyScanExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

pub(crate) fn shortcut_char(ch: char) -> Option<char> {
    // Latin events already work as bindings. Characters outside UTF-16 cannot
    // be mapped by VkKeyScanExW, which accepts a single WCHAR.
    if ch.is_ascii() || ch.len_utf16() != 1 {
        return None;
    }
    // The process layout may remain unchanged after switching languages
    // in Windows Terminal. Check the foreground window's layout first.
    // SAFETY: these calls only read OS state; NULL omits the output process ID.
    let active = unsafe {
        let window = GetForegroundWindow();
        let thread = GetWindowThreadProcessId(window, ptr::null_mut());
        GetKeyboardLayout(thread)
    };
    if let Some(key) = shortcut_char_in_layout(ch, active) {
        return Some(key);
    }
    // Events are asynchronous; the layout may have changed before processing.
    // Inspect already loaded layouts without loading or activating others.
    loaded_layouts()
        .into_iter()
        .filter(|layout| *layout != active)
        .find_map(|layout| shortcut_char_in_layout(ch, layout))
}

pub(super) fn loaded_layouts() -> Vec<HKL> {
    // SAFETY: request the size first, then pass a buffer of that length.
    // If the list grows between calls, Windows writes at most capacity entries.
    unsafe {
        let count = GetKeyboardLayoutList(0, ptr::null_mut());
        if count <= 0 {
            return Vec::new();
        }
        let mut layouts = vec![ptr::null_mut(); count as usize];
        let copied = GetKeyboardLayoutList(count, layouts.as_mut_ptr());
        layouts.truncate(copied.max(0) as usize);
        layouts
    }
}

pub(super) fn shortcut_char_in_layout(ch: char, layout: HKL) -> Option<char> {
    if ch.len_utf16() != 1 || layout.is_null() {
        return None;
    }
    // SAFETY: Windows supplied the layout. The function reads its mapping table
    // without changing the layout or keyboard state.
    let key = unsafe { VkKeyScanExW(ch as u16, layout) };
    if key == -1 || (key as u16 >> 8) & !1 != 0 {
        // Do not turn AltGr/IME layer characters into ordinary Ctrl/Alt shortcuts.
        return None;
    }
    let code = key as u8;
    match code {
        b'A'..=b'Z' => Some((code + b'a' - b'A') as char),
        b'0'..=b'9' => Some(code as char),
        // Canonical OEM key labels follow the US keyboard layout.
        0xBA => Some(';'),
        0xBB => Some('='),
        0xBC => Some(','),
        0xBD => Some('-'),
        0xBE => Some('.'),
        0xBF => Some('/'),
        0xC0 => Some('`'),
        0xDB => Some('['),
        0xDC | 0xE2 => Some('\\'),
        0xDD => Some(']'),
        0xDE => Some('\''),
        _ => None,
    }
}
