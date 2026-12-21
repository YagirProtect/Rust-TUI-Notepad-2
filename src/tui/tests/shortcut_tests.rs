use crate::contracts::{Key, KeyChord};
use crate::tui::shortcuts::{key_chord, key_chords_with_base};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[test]
fn ordinary_unicode_input_and_shift_selection_have_no_layout_fallback() {
    for modifiers in [KeyModifiers::NONE, KeyModifiers::SHIFT] {
        for ch in ['ф', 'Ф', 'ї', '界', '🦀'] {
            let event = KeyEvent::new(KeyCode::Char(ch), modifiers);
            let original = event;
            let chords: Vec<_> = key_chords_with_base(event, None).collect();
            assert_eq!(chords, [key_chord(event).unwrap()]);
            assert_eq!(event, original);
        }
    }
}

#[test]
fn explicit_unicode_bindings_are_case_insensitive_and_keep_shift_separate() {
    for (lower, upper) in [('ф', 'Ф'), ('ї', 'Ї'), ('é', 'É')] {
        let expected: KeyChord = format!("Ctrl+{lower}").parse().unwrap();
        assert_eq!(expected, format!("Ctrl+{upper}").parse().unwrap());
        let shifted = KeyEvent::new(
            KeyCode::Char(upper),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        );
        let chord = key_chord(shifted).unwrap();
        assert_eq!(chord.key, Key::Char(lower));
        assert!(chord.shift);
    }
}

#[test]
fn logical_shortcut_is_tried_before_the_windows_layout_fallback() {
    for modifiers in [
        KeyModifiers::CONTROL,
        KeyModifiers::ALT,
        KeyModifiers::SUPER,
        KeyModifiers::CONTROL | KeyModifiers::SHIFT,
    ] {
        let event = KeyEvent::new(KeyCode::Char('Ф'), modifiers);
        let chords: Vec<_> = key_chords_with_base(event, None).collect();
        assert_eq!(chords.first(), key_chord(event).as_ref());
        if let Some(base) = crate::platform::keyboard::shortcut_char('ф') {
            assert_eq!(chords.len(), 2);
            let mut expected = chords[0].clone();
            expected.key = Key::Char(base);
            assert_eq!(chords[1], expected);
        } else {
            assert_eq!(chords.len(), 1);
        }
    }
}

#[test]
fn ascii_shortcuts_and_non_character_keys_have_no_duplicate_candidates() {
    for code in [
        KeyCode::Char('c'),
        KeyCode::Char('K'),
        KeyCode::F(5),
        KeyCode::Left,
    ] {
        let event = KeyEvent::new(code, KeyModifiers::CONTROL);
        assert_eq!(
            key_chords_with_base(event, None).collect::<Vec<_>>(),
            [key_chord(event).unwrap()]
        );
    }
}

#[test]
fn terminal_base_key_takes_priority_over_os_mapping_and_keeps_modifiers() {
    use crate::tui::shortcuts::key_chords_with_base;
    let event = KeyEvent::new(
        KeyCode::Char('Ф'),
        KeyModifiers::CONTROL | KeyModifiers::SHIFT,
    );
    let chords: Vec<_> = key_chords_with_base(event, Some('Q')).collect();
    assert_eq!(
        chords,
        [
            "Ctrl+Shift+ф".parse().unwrap(),
            "Ctrl+Shift+q".parse().unwrap()
        ]
    );
    let plain = KeyEvent::new(KeyCode::Char('ф'), KeyModifiers::NONE);
    assert_eq!(
        key_chords_with_base(plain, Some('a')).collect::<Vec<_>>(),
        [key_chord(plain).unwrap()]
    );
}
