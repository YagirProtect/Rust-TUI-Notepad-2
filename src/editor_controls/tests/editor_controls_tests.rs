use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{Terminal, backend::TestBackend, layout::Rect};
use std::collections::HashMap;

use super::support::EditorTest;
use crate::contracts::{UiCommand, UiContent, UiNodeId, UiParent, UiRegion};
use crate::core::document::{c_transaction::Transaction, e_edit_action::EEditAction};
use crate::tui::c_ui_interaction_state::UiInteractionState;

fn geometry(app: &EditorTest, width: u16, height: u16) -> HashMap<UiNodeId, Rect> {
    app.layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, width, height))
}

fn insert(app: &mut EditorTest, node: u64, position: usize, text: &str) {
    let document_id = app.controls.editors[&UiNodeId(node)].view.document_id();
    app.workspace
        .document_mut(document_id)
        .unwrap()
        .transaction_apply(Transaction::new(&[EEditAction::Insert {
            position,
            text: text.to_owned(),
        }]))
        .unwrap();
    assert!(app.apply_document_notifications());
}

#[test]
fn default_plugin_places_menu_above_the_document_and_cursor() {
    let mut app =
        EditorTest::with_script(std::path::Path::new("plugins/default/plugin.lua")).unwrap();
    let id = app
        .ui_tree
        .nodes()
        .find(|node| matches!(node.content, UiContent::Editor { .. }))
        .unwrap()
        .id;
    let rectangles = geometry(&app, 80, 24);
    assert_eq!(rectangles[&id], Rect::new(0, 2, 80, 21));
    let menu = app.ui_tree.roots(UiRegion::Top).next().unwrap();
    assert_eq!(app.ui_tree.node(menu).unwrap().content, UiContent::Row);
    assert_eq!(rectangles[&menu], Rect::new(0, 0, 80, 1));
    let buttons = app.ui_tree.children(menu).unwrap().to_vec();
    assert_eq!(buttons.len(), 4);
    let mut captions = Vec::new();
    for button in &buttons {
        assert!(matches!(
            app.ui_tree.node(*button).unwrap().content,
            UiContent::Button { .. }
        ));
        let caption = app.ui_tree.children(*button).unwrap()[0];
        let UiContent::Text { text, .. } = &app.ui_tree.node(caption).unwrap().content else {
            panic!("menu caption expected")
        };
        captions.push(text.clone());
        assert_eq!(rectangles[&caption], rectangles[button]);
    }
    assert_eq!(captions, ["File", "Edit", "Plugins", "About"]);
    let document_id = app.controls.editors[&id].view.document_id();
    assert_eq!(app.workspace.document(document_id).unwrap().char_count(), 0);
    assert_eq!(app.controls.focused_editor, Some(id));
    let snapshots = app.editor_snapshots(&rectangles, true);
    assert_eq!(snapshots[&id].cursor, Some((0, 0)));
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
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
    let cursor = terminal.get_cursor_position().unwrap();
    assert_eq!((cursor.x, cursor.y), (0, 2));
    let buffer = terminal.backend().buffer();
    for (button, caption) in buttons.iter().zip(captions) {
        let x = rectangles[button].x + 2;
        let actual: String = (0..caption.len() as u16)
            .map(|offset| buffer[(x + offset, 0)].symbol())
            .collect();
        assert_eq!(actual, caption);
    }
    assert_eq!(buffer[(79, 0)].bg, ratatui::style::Color::Rgb(44, 52, 68));
    assert_eq!(
        terminal.backend().buffer()[(79, 22)].bg,
        ratatui::style::Color::Rgb(24, 28, 36)
    );
    assert_eq!(buffer[(79, 23)].bg, ratatui::style::Color::Rgb(35, 47, 65));
    assert!(
        app.editor_snapshots(&rectangles, false)[&id]
            .cursor
            .is_none()
    );
}

#[test]
fn document_text_tabs_and_wide_characters_have_correct_screen_cursor_and_mouse_positions() {
    let mut app = EditorTest::with_source("editor.create_editor({region='center'})").unwrap();
    insert(&mut app, 1, 0, "\t界a\nsecond");
    let id = app.controls.editors[&UiNodeId(1)].view.document_id();
    let length = app.workspace.document(id).unwrap().char_count();
    app.controls
        .editors
        .get_mut(&UiNodeId(1))
        .unwrap()
        .view
        .set_cursor(2, length)
        .unwrap();
    let rectangles = geometry(&app, 20, 4);
    let snapshots = app.editor_snapshots(&rectangles, true);
    assert_eq!(snapshots[&UiNodeId(1)].lines, vec!["    界a", "second"]);
    assert_eq!(snapshots[&UiNodeId(1)].cursor, Some((6, 0)));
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
    assert_eq!(terminal.backend().buffer()[(4, 0)].symbol(), "界");
    assert_eq!(terminal.backend().buffer()[(6, 0)].symbol(), "a");
    assert_eq!(terminal.backend().buffer()[(0, 1)].symbol(), "s");
    let cursor = terminal.get_cursor_position().unwrap();
    assert_eq!((cursor.x, cursor.y), (6, 0));
    for (x, expected) in [(5, 1), (6, 2), (19, 3)] {
        assert!(app.handle_editor_mouse(
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: x,
                row: 0,
                modifiers: KeyModifiers::NONE
            },
            &rectangles
        ));
        assert_eq!(
            app.controls.editors[&UiNodeId(1)].view.selection().head(),
            expected
        );
    }
}

#[test]
fn two_controls_have_independent_documents_views_focus_and_scrolling() {
    let mut app=EditorTest::with_source("editor.row({region='center',height='fill'},function() editor.create_editor({}); editor.create_editor({}) end)").unwrap();
    assert_ne!(
        app.controls.editors[&UiNodeId(2)].view.document_id(),
        app.controls.editors[&UiNodeId(3)].view.document_id()
    );
    insert(&mut app, 2, 0, "0123456789\nline2\nline3");
    assert_eq!(
        app.controls.editors[&UiNodeId(3)].view.selection().head(),
        0
    );
    let rectangles = geometry(&app, 12, 2);
    let snapshots = app.editor_snapshots(&rectangles, true);
    assert!(app.controls.editors[&UiNodeId(2)].scroll_line > 0);
    assert_eq!(app.controls.editors[&UiNodeId(3)].scroll_line, 0);
    assert!(snapshots[&UiNodeId(2)].cursor.is_some());
    assert!(snapshots[&UiNodeId(3)].cursor.is_none());
    assert!(app.handle_editor_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE), &rectangles));
    assert_eq!(app.controls.focused_editor, Some(UiNodeId(3)));
    assert!(app.handle_editor_key(
        KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT),
        &rectangles
    ));
    assert_eq!(app.controls.focused_editor, Some(UiNodeId(2)));
    let previous = app.controls.editors[&UiNodeId(2)].view.selection().head();
    app.handle_editor_key(
        KeyEvent::new(KeyCode::Left, KeyModifiers::NONE),
        &rectangles,
    );
    assert_eq!(
        app.controls.editors[&UiNodeId(2)].view.selection().head(),
        previous - 1
    );
}

#[test]
fn views_of_the_same_document_receive_changes_once_and_keep_independent_cursors() {
    let mut app = EditorTest::with_source("editor.create_editor({region='center'})").unwrap();
    let mut second = app.ui_tree.node(UiNodeId(1)).unwrap().clone();
    second.id = UiNodeId(2);
    app.ui_tree
        .apply(UiCommand::Create {
            parent: UiParent::Region(UiRegion::Center),
            node: second,
        })
        .unwrap();
    app.sync_editor_controls();
    assert_eq!(app.controls.subscriptions.len(), 1);
    insert(&mut app, 1, 0, "abc");
    for (id, pos) in [(1, 1), (2, 2)] {
        app.controls
            .editors
            .get_mut(&UiNodeId(id))
            .unwrap()
            .view
            .set_cursor(pos, 3)
            .unwrap();
    }
    insert(&mut app, 1, 1, "Z");
    assert_eq!(
        app.controls.editors[&UiNodeId(1)].view.selection().head(),
        2
    );
    assert_eq!(
        app.controls.editors[&UiNodeId(2)].view.selection().head(),
        3
    );
    let document_id = app.controls.editors[&UiNodeId(1)].view.document_id();
    app.ui_tree
        .apply(UiCommand::Remove { id: UiNodeId(1) })
        .unwrap();
    app.sync_editor_controls();
    assert!(!app.controls.editors.contains_key(&UiNodeId(1)));
    assert!(app.workspace.document(document_id).is_some());
}

#[test]
fn hiding_a_focused_control_or_clicking_an_overlay_removes_focus() {
    let mut app = EditorTest::with_source(
        "editor.create_editor({region='center'}); editor.create_text('overlay',{region='center'})",
    )
    .unwrap();
    let mut rectangles = geometry(&app, 20, 4);
    rectangles.insert(UiNodeId(2), rectangles[&UiNodeId(1)]);
    assert!(
        app.editor_snapshots(&rectangles, true)[&UiNodeId(1)]
            .cursor
            .is_none()
    );
    assert!(app.handle_editor_mouse(
        MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 0,
            row: 0,
            modifiers: KeyModifiers::NONE
        },
        &rectangles
    ));
    assert_eq!(app.controls.focused_editor, None);
    app.controls.focused_editor = Some(UiNodeId(1));
    app.ui_tree
        .apply(UiCommand::SetVisible {
            id: UiNodeId(1),
            visible: false,
        })
        .unwrap();
    let rectangles = geometry(&app, 20, 4);
    assert!(
        !app.editor_snapshots(&rectangles, true)
            .contains_key(&UiNodeId(1))
    );
    assert_eq!(app.controls.focused_editor, None);
}

#[test]
fn an_unknown_document_does_not_create_a_broken_view() {
    let app = EditorTest::with_source("editor.create_editor({document_id=184467})").unwrap();
    assert!(app.controls.editors.is_empty());
    assert!(matches!(
        app.ui_tree.node(UiNodeId(1)).unwrap().content,
        UiContent::Editor {
            document_id: Some(184467)
        }
    ));
}
