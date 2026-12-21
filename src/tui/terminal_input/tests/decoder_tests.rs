use super::super::TerminalDecoder;
use crossterm::event::{Event, KeyCode, KeyModifiers};

#[test]
fn kitty_preserves_base_layout_key_and_original_text() {
    let mut decoder = TerminalDecoder::new();
    let events = decoder.feed(b"\x1b[1092::97;5u");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].base_layout_key, Some('a'));
    let Event::Key(key) = events[0].event else {
        panic!("key event expected")
    };
    assert_eq!(key.code, KeyCode::Char('ф'));
    assert_eq!(key.modifiers, KeyModifiers::CONTROL);
}

#[test]
fn escape_timeout_never_flushes_a_partial_csi_or_utf8_character() {
    let mut decoder = TerminalDecoder::new();
    assert!(decoder.feed(b"\x1b").is_empty());
    assert!(decoder.has_pending_escape());
    assert_eq!(
        decoder.flush_escape()[0].event,
        Event::Key(crossterm::event::KeyEvent::new(
            KeyCode::Esc,
            KeyModifiers::NONE
        ))
    );
    assert!(decoder.feed(b"\x1b[1092::").is_empty());
    assert!(!decoder.has_pending_escape());
    assert!(decoder.flush_escape().is_empty());
    assert_eq!(decoder.feed(b"97;5u")[0].base_layout_key, Some('a'));
    assert!(decoder.feed(&[0xd1]).is_empty());
    assert!(!decoder.has_pending_escape());
    assert!(decoder.flush_escape().is_empty());
    assert_eq!(
        decoder.feed(&[0x84])[0].event,
        Event::Key(crossterm::event::KeyEvent::new(
            KeyCode::Char('ф'),
            KeyModifiers::NONE
        ))
    );
}

#[test]
fn legacy_keys_mouse_focus_and_paste_remain_distinct_events() {
    let mut decoder = TerminalDecoder::new();
    let events = decoder.feed(b"\x01\x03\x18\x16\x1a\x19\r\x7f\x1b[A\x1b[Z\x1bOP\x1bk\x1b[I\x1b[O\x1b[<0;3;4M\x1b[<32;4;4M\x1b[<0;4;4m\x1b[200~paste\r\n\x03\x1b[201~");
    let keys: Vec<_> = events
        .iter()
        .filter_map(|event| match event.event {
            Event::Key(key) => Some((key.code, key.modifiers)),
            _ => None,
        })
        .collect();
    assert_eq!(
        keys,
        [
            (KeyCode::Char('a'), KeyModifiers::CONTROL),
            (KeyCode::Char('c'), KeyModifiers::CONTROL),
            (KeyCode::Char('x'), KeyModifiers::CONTROL),
            (KeyCode::Char('v'), KeyModifiers::CONTROL),
            (KeyCode::Char('z'), KeyModifiers::CONTROL),
            (KeyCode::Char('y'), KeyModifiers::CONTROL),
            (KeyCode::Enter, KeyModifiers::NONE),
            (KeyCode::Backspace, KeyModifiers::NONE),
            (KeyCode::Up, KeyModifiers::NONE),
            (KeyCode::BackTab, KeyModifiers::SHIFT),
            (KeyCode::F(1), KeyModifiers::NONE),
            (KeyCode::Char('k'), KeyModifiers::ALT),
        ]
    );
    assert!(events.iter().any(|event| event.event == Event::FocusGained));
    assert!(events.iter().any(|event| event.event == Event::FocusLost));
    let mice: Vec<_> = events
        .iter()
        .filter_map(|event| match event.event {
            Event::Mouse(mouse) => Some(mouse),
            _ => None,
        })
        .collect();
    assert_eq!(mice.len(), 3);
    assert_eq!((mice[0].column, mice[0].row), (2, 3));
    assert!(matches!(
        mice[1].kind,
        crossterm::event::MouseEventKind::Drag(crossterm::event::MouseButton::Left)
    ));
    assert_eq!(
        events.last().unwrap().event,
        Event::Paste("paste\n\x03".into())
    );
}

#[test]
fn arbitrary_read_boundaries_preserve_keyboard_mouse_utf8_and_paste() {
    let bytes =
        "\x1b[1092::97;5u\x1b[1103:1071:122;6:2u\x1b[<0;3;4M\x1b[200~🦀\r\nф\x1b[201~\x1bOP\x1bкЖ"
            .as_bytes();
    let expected = TerminalDecoder::new().feed(bytes);
    for split in 0..=bytes.len() {
        let mut decoder = TerminalDecoder::new();
        let mut events = decoder.feed(&bytes[..split]);
        events.extend(decoder.feed(&bytes[split..]));
        assert_eq!(events, expected, "split at byte {split}");
    }
    let mut decoder = TerminalDecoder::new();
    let mut events = Vec::new();
    for byte in bytes {
        events.extend(decoder.feed(&[*byte]));
    }
    assert_eq!(events, expected);
}

#[test]
fn legacy_alt_unicode_is_not_discarded() {
    let mut decoder = TerminalDecoder::new();
    let events = decoder.feed("\x1bк".as_bytes());
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(
        events[0].event,
        Event::Key(crossterm::event::KeyEvent::new(
            KeyCode::Char('к'),
            KeyModifiers::ALT
        ))
    );
}

#[test]
fn kitty_shift_repeat_release_and_mac_command_modifier_are_preserved() {
    use crossterm::event::KeyEventKind;
    let mut decoder = TerminalDecoder::new();
    let events = decoder.feed(b"\x1b[1103:1071:122;6:2u\x1b[1103:1071:122;6:3u\x1b[1089::99;9u");
    assert_eq!(events.len(), 3);
    for (index, kind) in [(0, KeyEventKind::Repeat), (1, KeyEventKind::Release)] {
        let Event::Key(key) = events[index].event else {
            panic!("key expected")
        };
        assert_eq!(key.code, KeyCode::Char('Я'));
        assert_eq!(key.modifiers, KeyModifiers::CONTROL | KeyModifiers::SHIFT);
        assert_eq!(key.kind, kind);
        assert_eq!(events[index].base_layout_key, Some('z'));
    }
    let Event::Key(command) = events[2].event else {
        panic!("key expected")
    };
    assert_eq!(command.modifiers, KeyModifiers::SUPER);
    assert_eq!(events[2].base_layout_key, Some('c'));
}

#[test]
fn large_paste_stays_one_event_and_control_sequences_inside_are_text() {
    let text = format!("{}\x1b[1092::97;5u\x03", "🦀".repeat(20000));
    let bytes = format!("\x1b[200~{text}\x1b[201~");
    let mut decoder = TerminalDecoder::new();
    let mut events = Vec::new();
    for chunk in bytes.as_bytes().chunks(1024) {
        events.extend(decoder.feed(chunk));
    }
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event, Event::Paste(text));
    assert_eq!(events[0].base_layout_key, None);
}

#[test]
fn malformed_sequences_do_not_leak_control_parameters_as_text() {
    let mut decoder = TerminalDecoder::new();
    let events = decoder.feed(b"\x1b[9999999999999999999999u\x1b[0;0;0y\x1b[1092::97;5u");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].base_layout_key, Some('a'));
}
