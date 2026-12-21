use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, layout::Rect};

use super::support::EditorTest;
use crate::contracts::{UiCommand, UiNodeId, UiParent, UiRegion};
use crate::tui::c_ui_interaction_state::UiInteractionState;

fn app() -> EditorTest {
    EditorTest::with_source("editor.create_editor({region='center'})").unwrap()
}

fn press(app: &mut EditorTest, code: KeyCode, modifiers: KeyModifiers) -> bool {
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 60, 8));
    app.handle_editor_key(KeyEvent::new(code, modifiers), &rectangles)
}

fn paste(app: &mut EditorTest, text: &str) -> bool {
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 60, 8));
    app.handle_editor_paste(text, &rectangles)
}

fn text(app: &EditorTest, node: u64) -> String {
    let id = app.controls.editors[&UiNodeId(node)].view.document_id();
    app.workspace.document(id).unwrap().text().join("\n")
}

#[test]
fn unicode_typing_enter_and_midline_insertion_update_document_cursor_and_frame() {
    let mut app = app();
    for ch in "Привет界".chars() {
        assert!(press(&mut app, KeyCode::Char(ch), KeyModifiers::NONE));
    }
    assert!(press(&mut app, KeyCode::Enter, KeyModifiers::NONE));
    for ch in "Rust".chars() {
        press(&mut app, KeyCode::Char(ch), KeyModifiers::NONE);
    }
    press(&mut app, KeyCode::Left, KeyModifiers::NONE);
    press(&mut app, KeyCode::Char('!'), KeyModifiers::NONE);
    assert_eq!(text(&app, 1), "Привет界\nRus!t");
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().head(),
        12
    );
    assert!(!app.apply_document_notifications());
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 20, 4));
    let snapshots = app.editor_snapshots(&rectangles, true);
    let mut terminal = Terminal::new(TestBackend::new(20, 4)).unwrap();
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
    assert_eq!(terminal.backend().buffer()[(3, 1)].symbol(), "!");
    assert_eq!(terminal.backend().buffer()[(4, 1)].symbol(), "t");
    let cursor = terminal.get_cursor_position().unwrap();
    assert_eq!((cursor.x, cursor.y), (4, 1));
}

#[test]
fn backspace_and_delete_merge_lines_and_handle_document_boundaries() {
    let mut app = app();
    paste(&mut app, "a\nb");
    app.controls
        .editors
        .get_mut(&UiNodeId(1))
        .unwrap()
        .view
        .set_cursor(2, 3)
        .unwrap();
    press(&mut app, KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(text(&app, 1), "ab");
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().head(),
        1
    );
    press(&mut app, KeyCode::Char('z'), KeyModifiers::CONTROL);
    assert_eq!(text(&app, 1), "a\nb");
    app.controls
        .editors
        .get_mut(&UiNodeId(1))
        .unwrap()
        .view
        .set_cursor(1, 3)
        .unwrap();
    press(&mut app, KeyCode::Delete, KeyModifiers::NONE);
    assert_eq!(text(&app, 1), "ab");
    app.controls
        .editors
        .get_mut(&UiNodeId(1))
        .unwrap()
        .view
        .set_cursor(0, 2)
        .unwrap();
    assert!(!press(&mut app, KeyCode::Backspace, KeyModifiers::NONE));
    app.controls
        .editors
        .get_mut(&UiNodeId(1))
        .unwrap()
        .view
        .set_cursor(2, 2)
        .unwrap();
    assert!(!press(&mut app, KeyCode::Delete, KeyModifiers::NONE));
    assert_eq!(text(&app, 1), "ab");
}

#[test]
fn paste_normalizes_line_endings_and_undoes_in_one_step() {
    let mut app = app();
    assert!(paste(&mut app, "one\r\ntwo\rthree"));
    assert_eq!(text(&app, 1), "one\ntwo\nthree");
    press(&mut app, KeyCode::Char('z'), KeyModifiers::CONTROL);
    assert_eq!(text(&app, 1), "");
    press(&mut app, KeyCode::Char('y'), KeyModifiers::CONTROL);
    assert_eq!(text(&app, 1), "one\ntwo\nthree");
    assert!(!paste(&mut app, ""));
}

#[test]
fn typing_or_pasting_over_a_selection_is_one_atomic_replacement() {
    for replacement in ["Q", "X\nY"] {
        let mut app = app();
        paste(&mut app, "abcdef");
        let view = &mut app.controls.editors.get_mut(&UiNodeId(1)).unwrap().view;
        view.set_cursor(1, 6).unwrap();
        view.extend_selection(4, 6).unwrap();
        if replacement == "Q" {
            press(&mut app, KeyCode::Char('Q'), KeyModifiers::SHIFT);
        } else {
            paste(&mut app, replacement);
        }
        assert_eq!(text(&app, 1), format!("a{replacement}ef"));
        press(&mut app, KeyCode::Char('z'), KeyModifiers::CONTROL);
        assert_eq!(text(&app, 1), "abcdef");
        press(
            &mut app,
            KeyCode::Char('Z'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        );
        assert_eq!(text(&app, 1), format!("a{replacement}ef"));
    }
}

#[test]
fn focus_directs_input_to_only_one_editor_and_no_focus_ignores_input() {
    let mut app=EditorTest::with_source("editor.row({region='center',height='fill'},function() editor.create_editor({}); editor.create_editor({}) end)").unwrap();
    press(&mut app, KeyCode::Char('A'), KeyModifiers::SHIFT);
    assert_eq!(text(&app, 2), "A");
    assert_eq!(text(&app, 3), "");
    press(&mut app, KeyCode::Tab, KeyModifiers::NONE);
    paste(&mut app, "B");
    assert_eq!(text(&app, 2), "A");
    assert_eq!(text(&app, 3), "B");
    app.controls.focused_editor = None;
    assert!(!press(&mut app, KeyCode::Char('x'), KeyModifiers::NONE));
    assert!(!paste(&mut app, "ignored"));
    app.controls.focused_editor = Some(UiNodeId(3));
    assert!(!press(&mut app, KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(!press(&mut app, KeyCode::Char('\0'), KeyModifiers::NONE));
    assert_eq!(text(&app, 3), "B");
}

#[test]
fn input_and_undo_transform_all_views_of_a_shared_document_once() {
    let mut app = app();
    let mut second = app.ui_tree.node(UiNodeId(1)).unwrap().clone();
    second.id = UiNodeId(2);
    app.ui_tree
        .apply(UiCommand::Create {
            parent: UiParent::Region(UiRegion::Center),
            node: second,
        })
        .unwrap();
    app.sync_editor_controls();
    paste(&mut app, "abc");
    app.controls
        .editors
        .get_mut(&UiNodeId(1))
        .unwrap()
        .view
        .set_cursor(1, 3)
        .unwrap();
    app.controls
        .editors
        .get_mut(&UiNodeId(2))
        .unwrap()
        .view
        .set_cursor(0, 3)
        .unwrap();
    press(&mut app, KeyCode::Char('X'), KeyModifiers::NONE);
    assert_eq!(text(&app, 2), "aXbc");
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().head(),
        2
    );
    assert_eq!(
        app.controls.editors[&UiNodeId(2)].view.selection().head(),
        0
    );
    press(&mut app, KeyCode::Char('z'), KeyModifiers::CONTROL);
    assert_eq!(text(&app, 2), "abc");
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().head(),
        1
    );
    assert_eq!(
        app.controls.editors[&UiNodeId(2)].view.selection().head(),
        0
    );
    assert!(!app.apply_document_notifications());
}
