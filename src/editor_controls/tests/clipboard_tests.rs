use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::Rect;

use super::support::EditorTest;
use crate::contracts::UiNodeId;

fn app(text: &str) -> EditorTest {
    let mut app = EditorTest::with_source("editor.create_editor({region='center'})").unwrap();
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 40, 8));
    app.handle_editor_paste(text, &rectangles);
    app
}

fn ctrl(app: &mut EditorTest, ch: char) -> bool {
    key(app, ch, KeyEventKind::Press)
}

fn key(app: &mut EditorTest, ch: char, kind: KeyEventKind) -> bool {
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 40, 8));
    app.handle_editor_key(
        KeyEvent::new_with_kind(KeyCode::Char(ch), KeyModifiers::CONTROL, kind),
        &rectangles,
    )
}

fn select(app: &mut EditorTest, anchor: usize, head: usize) {
    let length = text(app).chars().count();
    let view = &mut app.controls.editors.get_mut(&UiNodeId(1)).unwrap().view;
    view.set_cursor(anchor, length).unwrap();
    view.extend_selection(head, length).unwrap();
}

fn text(app: &EditorTest) -> String {
    let doc = app.controls.editors[&UiNodeId(1)].view.document_id();
    app.workspace.document(doc).unwrap().text().join("\n")
}

fn version(app: &EditorTest) -> u64 {
    let doc = app.controls.editors[&UiNodeId(1)].view.document_id();
    app.workspace.document(doc).unwrap().version()
}

#[test]
fn copy_reads_reversed_unicode_selection_with_newlines_without_editing() {
    let mut app = app("а🦀\n界б\n");
    select(&mut app, 5, 1);
    assert!(!ctrl(&mut app, 'c'));
    assert_eq!(app.clipboard.text.as_deref(), Some("🦀\n界б"));
    assert_eq!(text(&app), "а🦀\n界б\n");
    assert_eq!(version(&app), 1);
    let selection = app.controls.editors[&UiNodeId(1)].view.selection();
    assert_eq!((selection.anchor(), selection.head()), (5, 1));
    ctrl(&mut app, 'z');
    assert_eq!(text(&app), ""); // Copying must not add a history entry.
}

#[test]
fn cut_is_one_transaction_and_undo_redo_update_all_views() {
    let mut app = app("а🦀\n界б\n");
    let mut second = app.ui_tree.node(UiNodeId(1)).unwrap().clone();
    second.id = UiNodeId(2);
    app.ui_tree
        .apply(crate::contracts::UiCommand::Create {
            parent: crate::contracts::UiParent::Region(crate::contracts::UiRegion::Center),
            node: second,
        })
        .unwrap();
    app.sync_editor_controls();
    app.controls
        .editors
        .get_mut(&UiNodeId(2))
        .unwrap()
        .view
        .set_cursor(6, 6)
        .unwrap();
    select(&mut app, 5, 1);
    assert!(ctrl(&mut app, 'x'));
    assert_eq!(app.clipboard.text.as_deref(), Some("🦀\n界б"));
    assert_eq!(text(&app), "а\n");
    assert_eq!(version(&app), 2);
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().head(),
        1
    );
    assert_eq!(
        app.controls.editors[&UiNodeId(2)].view.selection().head(),
        2
    );
    assert!(!app.controls.process_document_changes());
    ctrl(&mut app, 'z');
    assert_eq!(text(&app), "а🦀\n界б\n");
    ctrl(&mut app, 'y');
    assert_eq!(text(&app), "а\n");
    assert_eq!(app.clipboard.writes, 1);
}

#[test]
fn failed_cut_preserves_selection_document_version_and_history() {
    let mut app = app("abc");
    select(&mut app, 0, 2);
    app.clipboard.fail_write = true;
    assert!(!ctrl(&mut app, 'x'));
    assert_eq!(text(&app), "abc");
    assert_eq!(version(&app), 1);
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().range(),
        0..2
    );
    ctrl(&mut app, 'z');
    assert_eq!(text(&app), "");
}

#[test]
fn paste_replaces_selection_normalizes_newlines_and_undoes_once() {
    let mut app = app("абвг");
    select(&mut app, 3, 1);
    app.clipboard.text = Some("🦀\r\n界\r!".to_owned());
    assert!(ctrl(&mut app, 'v'));
    assert_eq!(text(&app), "а🦀\n界\n!г");
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().head(),
        6
    );
    ctrl(&mut app, 'z');
    assert_eq!(text(&app), "абвг");
    ctrl(&mut app, 'y');
    assert_eq!(text(&app), "а🦀\n界\n!г");
    assert_eq!(app.clipboard.reads, 1);
}

#[test]
fn empty_selection_empty_clipboard_and_clipboard_errors_are_noops() {
    let mut app = app("abc");
    app.clipboard.text = Some("keep".to_owned());
    assert!(!ctrl(&mut app, 'c'));
    assert!(!ctrl(&mut app, 'x'));
    assert_eq!(app.clipboard.writes, 0);
    select(&mut app, 0, 2);
    for value in [None, Some(String::new())] {
        app.clipboard.text = value;
        assert!(!ctrl(&mut app, 'v'));
    }
    app.clipboard.fail_read = true;
    assert!(!ctrl(&mut app, 'v'));
    assert_eq!(text(&app), "abc");
    assert_eq!(version(&app), 1);
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().range(),
        0..2
    );
}

#[test]
fn select_all_and_clipboard_bindings_respect_focus_and_ignore_repeat() {
    let mut app = app("abc");
    assert!(ctrl(&mut app, 'a'));
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().range(),
        0..3
    );
    for ch in ['c', 'x', 'v'] {
        assert!(!key(&mut app, ch, KeyEventKind::Repeat));
    }
    assert_eq!((app.clipboard.reads, app.clipboard.writes), (0, 0));
    app.controls.focused_editor = None;
    for ch in ['a', 'c', 'x', 'v'] {
        assert!(!ctrl(&mut app, ch));
    }
    assert_eq!((app.clipboard.reads, app.clipboard.writes), (0, 0));
    assert_eq!(text(&app), "abc");
}

#[test]
fn russian_layout_preserves_select_copy_cut_paste_undo_and_redo() {
    if crate::platform::keyboard::shortcut_char('ф') != Some('a') {
        eprintln!("Russian layout is not loaded; OS-specific shortcut regression skipped");
        return;
    }
    let mut app = app("а🦀\n界б");
    assert!(ctrl(&mut app, 'ф')); // A
    assert!(!ctrl(&mut app, 'с')); // C
    assert_eq!(app.clipboard.text.as_deref(), Some("а🦀\n界б"));
    assert!(ctrl(&mut app, 'ч')); // X
    assert_eq!(text(&app), "");
    assert!(ctrl(&mut app, 'я')); // Z
    assert_eq!(text(&app), "а🦀\n界б");
    assert!(ctrl(&mut app, 'ф'));
    app.clipboard.text = Some("replacement".into());
    assert!(ctrl(&mut app, 'м')); // V
    assert_eq!(text(&app), "replacement");
    assert!(ctrl(&mut app, 'я'));
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 40, 8));
    assert!(app.handle_editor_key(
        KeyEvent::new(
            KeyCode::Char('Я'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        ),
        &rectangles
    ));
    assert_eq!(text(&app), "replacement");
    assert!(ctrl(&mut app, 'я'));
    assert!(ctrl(&mut app, 'н')); // Y
    assert_eq!(text(&app), "replacement");
}
