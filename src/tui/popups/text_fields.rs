use crate::contracts::{UiContent, UiNodeId, UiParent};
use crate::tui::c_ui_input::UiInput;
use crate::tui::ui_tree::c_ui_tree::UiTree;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Position, Rect};
use std::collections::HashMap;

pub(super) fn is_field(id: UiNodeId, tree: &UiTree) -> bool {
    matches!(
        tree.node(id).map(|node| &node.content),
        Some(UiContent::TextInput { .. })
    )
}

pub(super) fn target_at(
    position: Position,
    tree: &UiTree,
    rectangles: &HashMap<UiNodeId, Rect>,
) -> Option<UiNodeId> {
    let mut id = UiInput::node_at(position, tree, rectangles)?;
    loop {
        if matches!(
            tree.node(id)?.content,
            UiContent::TextInput { .. } | UiContent::Button { .. } | UiContent::DragButton { .. }
        ) {
            return Some(id);
        }
        let UiParent::Node(parent) = tree.parent(id)? else {
            return None;
        };
        id = parent;
    }
}

pub(super) fn key(key: &KeyEvent) -> Option<(String, Option<String>)> {
    if key.code == KeyCode::Enter
        && matches!(key.modifiers, KeyModifiers::CONTROL | KeyModifiers::ALT)
    {
        return Some(("newline".into(), None));
    }
    if crate::tui::shortcuts::key_chords_with_base(*key, None).any(|chord| {
        chord.control
            && !chord.alt
            && !chord.super_key
            && chord.key == crate::contracts::Key::character('a')
    }) {
        return Some(("select_all".into(), None));
    }
    if key.modifiers.intersects(
        KeyModifiers::CONTROL
            | KeyModifiers::ALT
            | KeyModifiers::SUPER
            | KeyModifiers::META
            | KeyModifiers::HYPER,
    ) {
        if key.modifiers == KeyModifiers::CONTROL
            && let Some(crate::contracts::KeyChord {
                key: crate::contracts::Key::Char(character),
                ..
            }) = crate::tui::shortcuts::key_chords_with_base(*key, None).last()
        {
            return Some((format!("ctrl_{character}"), None));
        }
        return None;
    }
    if let KeyCode::F(number) = key.code {
        let prefix = if key.modifiers.contains(KeyModifiers::SHIFT) {
            "shift_"
        } else {
            ""
        };
        return Some((format!("{prefix}f{number}"), None));
    }
    let name = match key.code {
        KeyCode::Char(char) if !char.is_control() => {
            return Some(("text".into(), Some(char.to_string())));
        }
        KeyCode::Enter => "enter",
        KeyCode::Backspace => "backspace",
        KeyCode::Delete => "delete",
        KeyCode::Left => "left",
        KeyCode::Right => "right",
        KeyCode::Up => "up",
        KeyCode::Down => "down",
        KeyCode::Home => "home",
        KeyCode::End => "end",
        _ => return None,
    };
    let name = if key.modifiers.contains(KeyModifiers::SHIFT)
        && matches!(
            key.code,
            KeyCode::Left
                | KeyCode::Right
                | KeyCode::Up
                | KeyCode::Down
                | KeyCode::Home
                | KeyCode::End
                | KeyCode::Enter
        ) {
        format!("shift_{name}")
    } else {
        name.into()
    };
    Some((name, None))
}
