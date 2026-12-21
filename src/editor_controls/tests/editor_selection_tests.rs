use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{Terminal, backend::TestBackend, layout::Rect, style::Color};
use std::collections::HashMap;

use super::support::EditorTest;
use crate::contracts::{EditorSelectionSpan, UiCommand, UiNodeId};
use crate::tui::c_ui_interaction_state::UiInteractionState;

fn geometry(app: &EditorTest, width: u16, height: u16) -> HashMap<UiNodeId, Rect> {
    app.layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, width, height))
}

fn setup(text: &str) -> EditorTest {
    // Test selection geometry on an isolated editor, independently of the default menu.
    let mut app = EditorTest::with_source(
        r#"
        editor.create_editor({region='center', style={
            foreground={r=230,g=235,b=245}, background={r=24,g=28,b=36},
            selection_foreground={r=255,g=255,b=255},
            selection_background={r=55,g=95,b=155}
        }})
    "#,
    )
    .unwrap();
    let rectangles = geometry(&app, 40, 8);
    if !text.is_empty() {
        assert!(app.handle_editor_paste(text, &rectangles));
    }
    app.controls
        .editors
        .get_mut(&UiNodeId(1))
        .unwrap()
        .view
        .set_cursor(0, text.chars().count())
        .unwrap();
    app
}

fn key(app: &mut EditorTest, code: KeyCode, modifiers: KeyModifiers) {
    let rectangles = geometry(app, 40, 8);
    assert!(app.handle_editor_key(KeyEvent::new(code, modifiers), &rectangles));
}

fn mouse(
    app: &mut EditorTest,
    kind: MouseEventKind,
    column: u16,
    row: u16,
    modifiers: KeyModifiers,
) -> bool {
    let rectangles = geometry(app, 40, 8);
    app.handle_editor_mouse(
        MouseEvent {
            kind,
            column,
            row,
            modifiers,
        },
        &rectangles,
    )
}

fn text(app: &EditorTest) -> String {
    let id = app.controls.editors[&UiNodeId(1)].view.document_id();
    app.workspace.document(id).unwrap().text().join("\n")
}

#[test]
fn shift_arrows_extend_reverse_and_collapse_using_core_selection() {
    let mut app = setup("abc\ndef");
    key(&mut app, KeyCode::Right, KeyModifiers::NONE);
    key(&mut app, KeyCode::Right, KeyModifiers::SHIFT);
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().range(),
        1..2
    );
    key(&mut app, KeyCode::Down, KeyModifiers::SHIFT);
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().range(),
        1..6
    );
    key(&mut app, KeyCode::Left, KeyModifiers::NONE);
    assert!(
        app.controls.editors[&UiNodeId(1)]
            .view
            .selection()
            .is_empty()
    );
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().head(),
        1
    );
    key(&mut app, KeyCode::Left, KeyModifiers::SHIFT);
    let selection = app.controls.editors[&UiNodeId(1)].view.selection();
    assert_eq!(selection.anchor(), 1);
    assert_eq!(selection.head(), 0);
    assert_eq!(text(&app), "abc\ndef");
}

#[test]
fn mouse_drag_release_shift_click_and_normal_click_keep_the_right_anchor() {
    let mut app = setup("abc\ndef\nghi");
    assert!(mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        1,
        0,
        KeyModifiers::NONE
    ));
    assert!(mouse(
        &mut app,
        MouseEventKind::Drag(MouseButton::Left),
        2,
        1,
        KeyModifiers::NONE
    ));
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().range(),
        1..6
    );
    assert!(mouse(
        &mut app,
        MouseEventKind::Up(MouseButton::Left),
        2,
        1,
        KeyModifiers::NONE
    ));
    assert_eq!(app.controls.dragging_editor, None);
    assert!(!mouse(
        &mut app,
        MouseEventKind::Drag(MouseButton::Left),
        0,
        2,
        KeyModifiers::NONE
    ));
    mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        1,
        2,
        KeyModifiers::SHIFT,
    );
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().range(),
        1..9
    );
    mouse(
        &mut app,
        MouseEventKind::Up(MouseButton::Left),
        1,
        2,
        KeyModifiers::NONE,
    );
    mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        0,
        0,
        KeyModifiers::NONE,
    );
    assert!(
        app.controls.editors[&UiNodeId(1)]
            .view
            .selection()
            .is_empty()
    );
    mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        2,
        1,
        KeyModifiers::NONE,
    );
    mouse(
        &mut app,
        MouseEventKind::Drag(MouseButton::Left),
        1,
        0,
        KeyModifiers::NONE,
    );
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().anchor(),
        6
    );
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().head(),
        1
    );
}

#[test]
fn ctrl_a_replacement_deletion_and_undo_use_one_transaction() {
    for code in [KeyCode::Char('X'), KeyCode::Backspace, KeyCode::Delete] {
        let mut app = setup("abc\ndef");
        key(&mut app, KeyCode::Char('a'), KeyModifiers::CONTROL);
        assert_eq!(
            app.controls.editors[&UiNodeId(1)].view.selection().range(),
            0..7
        );
        key(&mut app, code, KeyModifiers::NONE);
        let expected = if code == KeyCode::Char('X') { "X" } else { "" };
        assert_eq!(text(&app), expected);
        key(&mut app, KeyCode::Char('z'), KeyModifiers::CONTROL);
        assert_eq!(text(&app), "abc\ndef");
        key(&mut app, KeyCode::Char('y'), KeyModifiers::CONTROL);
        assert_eq!(text(&app), expected);
    }
}

#[test]
fn selection_highlights_tabs_wide_glyphs_and_selected_newlines_with_lua_colors() {
    let mut app = setup("\t界a\n\nxyz");
    app.controls
        .editors
        .get_mut(&UiNodeId(1))
        .unwrap()
        .view
        .extend_selection(6, 8)
        .unwrap();
    let rectangles = geometry(&app, 12, 4);
    let snapshots = app.editor_snapshots(&rectangles, true);
    assert_eq!(
        snapshots[&UiNodeId(1)].selection,
        vec![
            EditorSelectionSpan {
                row: 0,
                start_column: 0,
                end_column: 8
            },
            EditorSelectionSpan {
                row: 1,
                start_column: 0,
                end_column: 1
            },
            EditorSelectionSpan {
                row: 2,
                start_column: 0,
                end_column: 1
            },
        ]
    );
    let mut terminal = Terminal::new(TestBackend::new(12, 4)).unwrap();
    terminal
        .draw(|frame| {
            app.renderer.render_with_editors(
                frame,
                &app.ui_tree,
                &rectangles,
                UiInteractionState::default(),
                &snapshots,
            );
            // The backend does not receive a wide character's continuation cell separately.
            assert_eq!(frame.buffer_mut()[(5, 0)].bg, Color::Rgb(55, 95, 155));
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    for point in [(0, 0), (4, 0), (7, 0), (0, 1), (0, 2)] {
        assert_eq!(buffer[point].bg, Color::Rgb(55, 95, 155), "at {point:?}");
        assert_eq!(buffer[point].fg, Color::Rgb(255, 255, 255));
    }
    for point in [(8, 0), (1, 1), (1, 2)] {
        assert_eq!(buffer[point].bg, Color::Rgb(24, 28, 36));
    }
    key(&mut app, KeyCode::Right, KeyModifiers::NONE);
    let snapshots = app.editor_snapshots(&rectangles, true);
    assert!(snapshots[&UiNodeId(1)].selection.is_empty());
    terminal
        .draw(|frame| {
            app.renderer.render_with_editors(
                frame,
                &app.ui_tree,
                &rectangles,
                UiInteractionState::default(),
                &snapshots,
            )
        })
        .unwrap();
    assert_eq!(
        terminal.backend().buffer()[(0, 0)].bg,
        Color::Rgb(24, 28, 36)
    );
}

#[test]
fn selection_is_clipped_to_the_horizontal_and_vertical_viewport() {
    let mut app = setup("0123456789");
    app.controls
        .editors
        .get_mut(&UiNodeId(1))
        .unwrap()
        .view
        .extend_selection(10, 10)
        .unwrap();
    let rectangles = geometry(&app, 4, 2);
    let snapshots = app.editor_snapshots(&rectangles, true);
    assert_eq!(snapshots[&UiNodeId(1)].scroll_column, 7);
    assert_eq!(
        snapshots[&UiNodeId(1)].selection,
        vec![EditorSelectionSpan {
            row: 0,
            start_column: 0,
            end_column: 3
        }]
    );
    let mut app = setup("a\nb\nc\nd");
    key(&mut app, KeyCode::Char('a'), KeyModifiers::CONTROL);
    let rectangles = geometry(&app, 4, 2);
    let snapshots = app.editor_snapshots(&rectangles, true);
    assert_eq!(app.controls.editors[&UiNodeId(1)].scroll_line, 2);
    assert_eq!(
        snapshots[&UiNodeId(1)].selection,
        vec![
            EditorSelectionSpan {
                row: 0,
                start_column: 0,
                end_column: 2
            },
            EditorSelectionSpan {
                row: 1,
                start_column: 0,
                end_column: 1
            },
        ]
    );
}

#[test]
fn hiding_the_dragged_editor_cancels_capture_without_resurrecting_it() {
    let mut app = setup("abcdef");
    mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        1,
        0,
        KeyModifiers::NONE,
    );
    assert_eq!(app.controls.dragging_editor, Some(UiNodeId(1)));
    app.ui_tree
        .apply(UiCommand::SetVisible {
            id: UiNodeId(1),
            visible: false,
        })
        .unwrap();
    let rectangles = geometry(&app, 40, 8);
    app.editor_snapshots(&rectangles, true);
    assert_eq!(app.controls.dragging_editor, None);
    app.ui_tree
        .apply(UiCommand::SetVisible {
            id: UiNodeId(1),
            visible: true,
        })
        .unwrap();
    assert!(!mouse(
        &mut app,
        MouseEventKind::Up(MouseButton::Left),
        5,
        0,
        KeyModifiers::NONE
    ));
    assert!(
        app.controls.editors[&UiNodeId(1)]
            .view
            .selection()
            .is_empty()
    );
}

#[test]
fn dragging_over_another_editor_keeps_capture_and_selections_independent() {
    let mut app=EditorTest::with_source("editor.row({region='center',height='fill'},function() editor.create_editor({}); editor.create_editor({}) end)").unwrap();
    let rectangles = geometry(&app, 12, 3);
    app.handle_editor_paste("abcdef", &rectangles);
    app.controls
        .editors
        .get_mut(&UiNodeId(2))
        .unwrap()
        .view
        .set_cursor(0, 6)
        .unwrap();
    for (kind, column) in [
        (MouseEventKind::Down(MouseButton::Left), 1),
        (MouseEventKind::Drag(MouseButton::Left), 8),
        (MouseEventKind::Up(MouseButton::Left), 8),
    ] {
        assert!(app.handle_editor_mouse(
            MouseEvent {
                kind,
                column,
                row: 0,
                modifiers: KeyModifiers::NONE
            },
            &rectangles
        ));
    }
    assert_eq!(app.controls.focused_editor, Some(UiNodeId(2)));
    assert_eq!(
        app.controls.editors[&UiNodeId(2)].view.selection().range(),
        1..6
    );
    assert!(
        app.controls.editors[&UiNodeId(3)]
            .view
            .selection()
            .is_empty()
    );
    app.handle_editor_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE), &rectangles);
    app.handle_editor_paste("other document", &rectangles);
    assert_eq!(
        app.controls.editors[&UiNodeId(2)].view.selection().range(),
        1..6
    );
}
