use super::super::windows::{loaded_layouts, shortcut_char_in_layout};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MAPVK_VK_TO_VSC, MapVirtualKeyExW, ToUnicodeEx, VK_SHIFT,
};

#[test]
fn installed_layouts_roundtrip_letter_keys_without_changing_keyboard_state() {
    let layouts = loaded_layouts();
    assert!(
        !layouts.is_empty(),
        "Windows must expose at least one loaded layout"
    );
    let mut checked = 0;
    let mut non_ascii = 0;
    for layout in layouts {
        for key in b'A'..=b'Z' {
            for shift in [false, true] {
                let mut state = [0u8; 256];
                if shift {
                    state[VK_SHIFT as usize] = 0x80;
                }
                let mut text = [0u16; 8];
                // SAFETY: buffers have the required size. Flag 4 prevents modifying
                // keyboard state or the dead-key queue. The layout is never activated.
                let count = unsafe {
                    let scan = MapVirtualKeyExW(key as u32, MAPVK_VK_TO_VSC, layout);
                    ToUnicodeEx(
                        key as u32,
                        scan,
                        state.as_ptr(),
                        text.as_mut_ptr(),
                        text.len() as i32,
                        4,
                        layout,
                    )
                };
                if count != 1 {
                    continue;
                }
                let Some(ch) = char::from_u32(text[0] as u32) else {
                    continue;
                };
                // Not every layout has an unambiguous reverse mapping.
                if let Some(mapped) = shortcut_char_in_layout(ch, layout) {
                    assert_eq!(
                        mapped,
                        key.to_ascii_lowercase() as char,
                        "character {ch:?}, layout {layout:p}"
                    );
                    checked += 1;
                    non_ascii += usize::from(!ch.is_ascii());
                }
            }
        }
    }
    assert!(checked >= 26);
    eprintln!("Checked {checked} letter mappings, including {non_ascii} non-ASCII mappings");
}

#[test]
fn unsupported_unicode_and_altgr_characters_do_not_become_letter_shortcuts() {
    for layout in loaded_layouts() {
        assert_eq!(shortcut_char_in_layout('🦀', layout), None);
        assert_eq!(shortcut_char_in_layout('\0', layout), None);
    }
}
