use super::support::EditorTest;
use crate::contracts::{UiCommand, UiContent, UiNodeId, UiParent, UiRegion};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;

#[test]
fn generated_editors_allow_selection_and_copy_but_reject_typing_paste_and_cut() {
    let mut app =
        EditorTest::with_source("editor.create_generated_editor({region='center'})").unwrap();
    let doc = app.controls.editors[&UiNodeId(1)].view.document_id();
    app.workspace
        .document_mut(doc)
        .unwrap()
        .replace_generated_text("Generated content")
        .unwrap();
    app.apply_document_notifications();
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 40, 10));
    assert!(!app.handle_editor_key(
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
        &rectangles
    ));
    assert!(!app.handle_editor_paste("User paste", &rectangles));
    app.handle_editor_key(
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL),
        &rectangles,
    );
    app.handle_editor_key(
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        &rectangles,
    );
    assert_eq!(app.clipboard.text.as_deref(), Some("Generated content"));
    let writes = app.clipboard.writes;
    app.handle_editor_key(
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL),
        &rectangles,
    );
    assert_eq!(app.clipboard.writes, writes);
    assert_eq!(
        app.workspace.document(doc).unwrap().text(),
        ["Generated content"]
    );
    assert!(
        app.editor_snapshots(&rectangles, true)[&UiNodeId(1)]
            .cursor
            .is_none()
    );
}

#[test]
fn generated_documents_live_until_their_last_view_is_removed() {
    let mut app =
        EditorTest::with_source("editor.create_generated_editor({region='center'})").unwrap();
    let doc = app.controls.editors[&UiNodeId(1)].view.document_id();
    let mut other = app.ui_tree.node(UiNodeId(1)).unwrap().clone();
    other.id = UiNodeId(2);
    other.content = UiContent::Editor {
        document_id: Some(doc),
    };
    app.ui_tree
        .apply(UiCommand::Create {
            parent: UiParent::Region(UiRegion::Right),
            node: other,
        })
        .unwrap();
    app.sync_editor_controls();
    app.ui_tree
        .apply(UiCommand::Remove { id: UiNodeId(1) })
        .unwrap();
    app.sync_editor_controls();
    assert!(app.workspace.document(doc).is_some());
    app.ui_tree
        .apply(UiCommand::Remove { id: UiNodeId(2) })
        .unwrap();
    app.sync_editor_controls();
    assert!(app.workspace.document(doc).is_none());
    assert!(app.controls.subscriptions.is_empty());
}
