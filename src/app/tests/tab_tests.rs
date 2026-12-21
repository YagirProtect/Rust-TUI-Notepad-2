use super::new_document_tests::{choose, edit, input, pump, temporary, with_tabs};
use crate::{
    app::App,
    contracts::{UiContent, UiNodeId, UiParent},
    platform::FileDialogChoice,
    tui::c_ui_input::UiInput,
};
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;

fn run(app: &mut App, name: &str) {
    app.command_system
        .borrow_mut()
        .enqueue(name.into())
        .unwrap();
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 200, 30));
    app.execute_queued_commands(&rects);
    pump(app);
}
fn active(app: &App) -> (UiNodeId, u64) {
    app.ui_tree
        .paint_order()
        .into_iter()
        .find_map(|id| match app.ui_tree.node(id).unwrap().content {
            UiContent::Editor {
                document_id: Some(doc),
            } => Some((id, doc)),
            _ => None,
        })
        .unwrap()
}
fn click(app: &mut App, id: UiNodeId) {
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 200, 30));
    let area = rects[&id];
    assert!(!area.is_empty());
    let mut input = UiInput::new();
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        let mouse = MouseEvent {
            kind,
            column: area.x,
            row: area.y,
            modifiers: KeyModifiers::NONE,
        };
        app.editor_controls
            .handle_mouse(mouse, &app.ui_tree, &app.workspace, &rects);
        if let Some(event) = input.handle_mouse(mouse, &app.ui_tree, &rects) {
            app.plugins_system.handle_ui_event(&event);
        }
    }
    pump(app);
}
fn tab_button(app: &App, name: &str) -> UiNodeId {
    let text = app
        .ui_tree
        .nodes()
        .find(
            |node| matches!(&node.content,UiContent::Text {text,..} if text==&format!(" {name} ") || text==&format!(" {name} * ")),
        )
        .unwrap()
        .id;
    let Some(UiParent::Node(button)) = app.ui_tree.parent(text) else {
        panic!()
    };
    button
}
fn switch(app: &mut App, name: &str) {
    let button = tab_button(app, name);
    click(app, button);
}
fn close(app: &mut App, name: &str) {
    let title = tab_button(app, name);
    let Some(UiParent::Node(row)) = app.ui_tree.parent(title) else {
        panic!()
    };
    let cross = app
        .ui_tree
        .children(row)
        .unwrap()
        .iter()
        .copied()
        .find(|id| *id != title)
        .unwrap();
    click(app, cross);
}
fn snapshot(app: &mut App) -> crate::contracts::EditorSnapshot {
    let (view, _) = active(app);
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 200, 30));
    app.editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rects, true)[&view]
        .clone()
}

#[test]
fn new_creates_distinct_views_and_switching_preserves_selection_cursor_and_scroll() {
    let (mut app, first, doc, _) = with_tabs(vec![]);
    edit(
        &mut app,
        &("long line ".repeat(35) + "\n" + &"line\n".repeat(40)),
    );
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 200, 30));
    app.editor_controls.handle_key(
        KeyEvent::new(KeyCode::Left, KeyModifiers::SHIFT),
        &mut app.workspace,
        &rects,
    );
    let before = snapshot(&mut app);
    run(&mut app, "file.new");
    let (second, other) = active(&app);
    assert_ne!(first, second);
    assert_ne!(doc, other);
    assert!(app.ui_tree.top_popup().is_none());
    assert_eq!(app.workspace.documents().count(), 2);
    edit(&mut app, "Second tab");
    switch(&mut app, "Untitled 1");
    assert_eq!(active(&app), (first, doc));
    assert_eq!(snapshot(&mut app), before);
    run(&mut app, "tabs.next");
    assert_eq!(active(&app), (second, other));
    assert_eq!(
        app.workspace.document(other).unwrap().text().join("\n"),
        "Second tab"
    );
}

#[test]
fn open_adds_a_filename_tab_without_discarding_the_current_document() {
    let path = temporary("opened.txt");
    std::fs::write(&path, "Loaded").unwrap();
    let (mut app, first, old, calls) = with_tabs(vec![FileDialogChoice::Selected(path.clone())]);
    edit(&mut app, "Unsaved original");
    run(&mut app, "file.open");
    let (view, loaded) = active(&app);
    assert_eq!(calls.get(), 1);
    assert_ne!(first, view);
    assert_ne!(old, loaded);
    assert_eq!(
        app.workspace.document(old).unwrap().text().join("\n"),
        "Unsaved original"
    );
    assert_eq!(
        app.workspace.document(loaded).unwrap().text().join("\n"),
        "Loaded"
    );
    let name = path.file_name().unwrap().to_string_lossy();
    assert!(tab_button(&app, &name).0 > 0);
    switch(&mut app, "Untitled 1");
    assert_eq!(active(&app), (first, old));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn cancelled_and_failed_open_do_not_leave_empty_tabs_or_documents() {
    for response in [
        FileDialogChoice::Cancelled,
        FileDialogChoice::Selected(temporary("missing.txt")),
    ] {
        let (mut app, view, doc, _) = with_tabs(vec![response]);
        run(&mut app, "file.open");
        pump(&mut app);
        assert_eq!(active(&app), (view, doc));
        assert_eq!(app.workspace.documents().count(), 1);
        assert_eq!(
            app.ui_tree
                .nodes()
                .filter(|node| matches!(node.content, UiContent::Editor { .. }))
                .count(),
            1
        );
    }
}

#[test]
fn close_tab_can_cancel_discard_or_save_and_last_close_creates_a_fresh_tab() {
    let (mut app, view, doc, _) = with_tabs(vec![]);
    edit(&mut app, "Keep");
    close(&mut app, "Untitled 1");
    choose(&mut app, "Cancel");
    assert_eq!(active(&app), (view, doc));
    close(&mut app, "Untitled 1");
    choose(&mut app, "Don't Save");
    assert_ne!(active(&app).1, doc);
    assert!(app.workspace.document(doc).is_none());
    assert_eq!(app.workspace.documents().count(), 1);

    let path = temporary("close-save.txt");
    let (mut app, _, doc, _) = with_tabs(vec![FileDialogChoice::Selected(path.clone())]);
    edit(&mut app, "Saved");
    close(&mut app, "Untitled 1");
    choose(&mut app, "Save");
    assert!(app.workspace.document(doc).is_none());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "Saved");
    assert!(!app.exit_requested);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn closing_an_inactive_tab_preserves_the_active_views_state() {
    let (mut app, _, old, _) = with_tabs(vec![]);
    edit(&mut app, "Old");
    run(&mut app, "file.new");
    edit(&mut app, "Active");
    let current = active(&app);
    let before = snapshot(&mut app);
    close(&mut app, "Untitled 1");
    choose(&mut app, "Don't Save");
    assert_eq!(active(&app), current);
    assert_eq!(snapshot(&mut app), before);
    assert!(app.workspace.document(old).is_none());
}

#[test]
fn save_as_updates_the_filename_and_close_errors_keep_the_tab() {
    let path = temporary("renamed.txt");
    let missing = temporary("missing-directory").join("file.txt");
    let (mut app, view, doc, _) = with_tabs(vec![
        FileDialogChoice::Selected(path.clone()),
        FileDialogChoice::Selected(missing),
    ]);
    edit(&mut app, "Text");
    run(&mut app, "file.save_as");
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    assert!(tab_button(&app, &name).0 > 0);
    assert_eq!(active(&app), (view, doc));
    run(&mut app, "file.new");
    edit(&mut app, "Cannot save");
    let new = active(&app);
    close(&mut app, "Untitled 2");
    choose(&mut app, "Save");
    assert_eq!(active(&app), new);
    assert!(app.workspace.document(new.1).is_some());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn headless_open_cancel_and_close_cancel_preserve_the_previous_tab() {
    let (mut app, view, doc, _) = with_tabs(vec![FileDialogChoice::Unavailable]);
    run(&mut app, "file.open");
    input(
        &mut app,
        Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
    );
    pump(&mut app);
    assert_eq!(active(&app), (view, doc));
    assert_eq!(app.workspace.documents().count(), 1);
    edit(&mut app, "Unsaved");
    close(&mut app, "Untitled 1");
    input(
        &mut app,
        Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
    );
    assert_eq!(active(&app), (view, doc));
}

#[test]
fn exit_checks_modified_documents_from_all_tabs() {
    let (mut app, _, _, _) = with_tabs(vec![]);
    edit(&mut app, "First");
    run(&mut app, "file.new");
    edit(&mut app, "Second");
    run(&mut app, "app.exit");
    choose(&mut app, "Don't Save");
    assert!(!app.exit_requested);
    choose(&mut app, "Don't Save");
    assert!(app.exit_requested);
}

#[test]
fn closing_one_view_of_a_shared_document_does_not_close_the_document() {
    use crate::contracts::{UiCommand, UiRegion};
    use crate::document_files::{DocumentOperation, DocumentRequest};
    let (mut app, view, doc, _) = with_tabs(vec![]);
    edit(&mut app, "Shared");
    let mut other = app.ui_tree.node(view).unwrap().clone();
    other.id = UiNodeId(1_000_000);
    app.ui_tree
        .apply(UiCommand::Create {
            parent: UiParent::Region(UiRegion::Right),
            node: other,
        })
        .unwrap();
    app.sync_ui_controls();
    let version = app.workspace.document(doc).unwrap().version();
    app.document_files
        .process(
            &DocumentRequest {
                token: 0,
                editor: view,
                operation: DocumentOperation::Close {
                    document_id: doc,
                    version,
                    save: false,
                    path: None,
                },
            },
            &mut app.workspace,
            &mut app.ui_tree,
        )
        .unwrap();
    assert!(app.workspace.document(doc).is_some());
    assert!(app.ui_tree.node(UiNodeId(1_000_000)).is_some());
}

fn has_caption(app: &App, name: &str, dirty: bool) -> bool {
    let expected = format!(" {name}{} ", if dirty { " *" } else { "" });
    app.ui_tree
        .nodes()
        .any(|node| matches!(&node.content,UiContent::Text {text,..} if text==&expected))
}

#[test]
fn tab_star_follows_typing_undo_and_redo_without_recreating_the_tab_button() {
    let (mut app, view, _, _) = with_tabs(vec![]);
    pump(&mut app);
    assert!(has_caption(&app, "Untitled 1", false));
    let button = tab_button(&app, "Untitled 1");
    edit(&mut app, "Changed");
    pump(&mut app);
    assert!(has_caption(&app, "Untitled 1", true));
    assert_eq!(tab_button(&app, "Untitled 1"), button);
    run(&mut app, "editor.undo");
    assert!(has_caption(&app, "Untitled 1", false));
    run(&mut app, "editor.redo");
    assert!(has_caption(&app, "Untitled 1", true));
    assert_eq!(active(&app).0, view);
}

#[test]
fn saving_removes_the_star_and_undo_redo_track_the_saved_contents() {
    let path = temporary("star-save.txt");
    let (mut app, _, _, _) = with_tabs(vec![FileDialogChoice::Selected(path.clone())]);
    edit(&mut app, "Saved");
    pump(&mut app);
    run(&mut app, "file.save");
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    assert!(has_caption(&app, &name, false));
    edit(&mut app, " edit");
    pump(&mut app);
    assert!(has_caption(&app, &name, true));
    run(&mut app, "editor.undo");
    assert!(has_caption(&app, &name, false));
    run(&mut app, "editor.redo");
    assert!(has_caption(&app, &name, true));
    run(&mut app, "file.save");
    assert!(has_caption(&app, &name, false));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn background_document_changes_update_the_inactive_tabs_star() {
    use crate::core::document::{c_transaction::Transaction, e_edit_action::EEditAction};
    let (mut app, _, old, _) = with_tabs(vec![]);
    run(&mut app, "file.new");
    let current = active(&app);
    app.workspace
        .document_mut(old)
        .unwrap()
        .transaction_apply(Transaction::new(&[EEditAction::Insert {
            position: 0,
            text: "Background".into(),
        }]))
        .unwrap();
    pump(&mut app);
    assert!(has_caption(&app, "Untitled 1", true));
    assert_eq!(active(&app), current);
    assert!(has_caption(&app, "Untitled 2", false));
    switch(&mut app, "Untitled 1");
    assert!(has_caption(&app, "Untitled 1", true));
    run(&mut app, "editor.undo");
    assert!(has_caption(&app, "Untitled 1", false));
}

#[test]
fn save_cancellation_and_error_keep_the_star() {
    for response in [
        FileDialogChoice::Cancelled,
        FileDialogChoice::Selected(temporary("missing").join("file.txt")),
    ] {
        let (mut app, _, _, _) = with_tabs(vec![response]);
        edit(&mut app, "Unsaved");
        pump(&mut app);
        run(&mut app, "file.save");
        assert!(has_caption(&app, "Untitled 1", true));
    }
}
