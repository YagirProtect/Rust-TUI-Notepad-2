use super::support::EditorTest;
use crate::contracts::UiNodeId;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

fn mouse(app: &mut EditorTest, kind: MouseEventKind, x: u16, y: u16) {
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 40, 6));
    assert!(app.handle_editor_mouse(
        MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE
        },
        &rectangles
    ));
}
fn click(app: &mut EditorTest, x: u16, y: u16) {
    mouse(app, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(app, MouseEventKind::Up(MouseButton::Left), x, y);
}

#[test]
fn double_click_selects_unicode_identifiers_and_mouse_release_keeps_the_whole_word() {
    let mut app =
        EditorTest::with_source("editor.create_editor({region='center',line_numbers=true})")
            .unwrap();
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 40, 6));
    app.handle_editor_paste("Привет foo_bar tail\n\t界next", &rectangles);
    app.apply_document_notifications();
    let doc = app.controls.editors[&UiNodeId(1)].view.document_id();
    let version = app.workspace.document(doc).unwrap().version();
    click(&mut app, 11, 0);
    let _ = app.handle_editor_mouse(
        MouseEvent {
            kind: MouseEventKind::Moved,
            column: 11,
            row: 0,
            modifiers: KeyModifiers::NONE,
        },
        &rectangles,
    );
    click(&mut app, 11, 0);
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().range(),
        7..14
    );
    assert_eq!(app.workspace.document(doc).unwrap().version(), version);
    // A keyboard movement ends the click sequence; the next click is a single click again.
    app.handle_editor_key(
        KeyEvent::new(KeyCode::Left, KeyModifiers::NONE),
        &rectangles,
    );
    click(&mut app, 11, 0);
    assert!(
        app.controls.editors[&UiNodeId(1)]
            .view
            .selection()
            .is_empty()
    );
    app.controls.cancel_drag();
    click(&mut app, 3, 0);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), 3, 0);
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 11, 0);
    mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 11, 0);
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().range(),
        0..14
    );
}

#[test]
fn double_click_maps_tabs_wide_characters_and_empty_lines_without_changing_text() {
    let mut app =
        EditorTest::with_source("editor.create_editor({region='center',line_numbers=true})")
            .unwrap();
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 40, 6));
    app.handle_editor_paste("\t界name\n", &rectangles);
    app.apply_document_notifications();
    click(&mut app, 9, 0);
    click(&mut app, 9, 0);
    let range = app.controls.editors[&UiNodeId(1)].view.selection().range();
    assert_eq!(range, 1..6);
    click(&mut app, 2, 1);
    click(&mut app, 2, 1);
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().range(),
        7..7
    );
}
