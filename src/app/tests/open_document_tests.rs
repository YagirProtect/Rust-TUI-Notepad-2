use super::new_document_tests::{bound, choose, edit, input, pump, temporary, with_dialog};
use crate::{
    app::App,
    contracts::UiContent,
    document_files::{DocumentOperation, DocumentRequest},
    platform::FileDialogChoice,
};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;

fn open(app: &mut App) {
    app.command_system
        .borrow_mut()
        .enqueue("file.open".into())
        .unwrap();
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 100, 30));
    app.execute_queued_commands(&rects);
    pump(app);
}

#[test]
fn clean_open_loads_unicode_normalizes_newlines_and_has_no_undo_history() {
    let source = temporary("open.txt");
    std::fs::write(&source, "First 🦀\r\nстрока\rEnd\n").unwrap();
    let (mut app, view, old, calls) = with_dialog(vec![FileDialogChoice::Selected(source.clone())]);
    open(&mut app);
    let loaded = bound(&app, view);
    assert_ne!(loaded, old);
    assert_eq!(calls.get(), 1);
    let doc = app.workspace.document_mut(loaded).unwrap();
    assert_eq!(doc.text().join("\n"), "First 🦀\nстрока\nEnd\n");
    doc.transaction_undo().unwrap();
    assert_eq!(doc.version(), 0);
    let status = app
        .document_files
        .process(
            &DocumentRequest {
                token: 0,
                editor: view,
                operation: DocumentOperation::Inspect,
            },
            &mut app.workspace,
            &mut app.ui_tree,
        )
        .unwrap();
    assert!(!status.dirty);
    assert_eq!(status.path, Some(source.to_string_lossy().into_owned()));
    assert!(app.ui_tree.top_popup().is_none());
    std::fs::remove_file(source).unwrap();
}

#[test]
fn cancelling_confirmation_never_opens_the_system_picker() {
    let (mut app, view, old, calls) = with_dialog(vec![]);
    edit(&mut app, "Keep this");
    open(&mut app);
    choose(&mut app, "Cancel");
    assert_eq!(calls.get(), 0);
    assert_eq!(bound(&app, view), old);
    assert_eq!(
        app.workspace.document(old).unwrap().text().join("\n"),
        "Keep this"
    );
}

#[test]
fn cancelling_open_or_save_keeps_unsaved_text_and_does_not_fall_back_to_tui() {
    for action in ["Save", "Don't Save"] {
        let (mut app, view, old, calls) = with_dialog(vec![FileDialogChoice::Cancelled]);
        edit(&mut app, "Unsaved");
        open(&mut app);
        choose(&mut app, action);
        assert_eq!(calls.get(), 1);
        assert_eq!(bound(&app, view), old);
        assert!(app.ui_tree.top_popup().is_none());
        assert_eq!(
            app.workspace.document(old).unwrap().text().join("\n"),
            "Unsaved"
        );
    }
}

#[test]
fn save_runs_before_open_and_successfully_loads_the_selected_document() {
    let saved = temporary("saved.txt");
    let source = temporary("source.txt");
    std::fs::write(&source, "Loaded").unwrap();
    let (mut app, view, old, calls) = with_dialog(vec![
        FileDialogChoice::Selected(saved.clone()),
        FileDialogChoice::Selected(source.clone()),
    ]);
    edit(&mut app, "Previous text");
    open(&mut app);
    choose(&mut app, "Save");
    assert_eq!(calls.get(), 2);
    assert_ne!(bound(&app, view), old);
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "Previous text");
    assert_eq!(
        app.workspace
            .document(bound(&app, view))
            .unwrap()
            .text()
            .join("\n"),
        "Loaded"
    );
    for path in [saved, source] {
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn save_uses_the_loaded_documents_path_without_an_extra_save_dialog() {
    let first = temporary("first.txt");
    let second = temporary("second.txt");
    std::fs::write(&first, "First").unwrap();
    std::fs::write(&second, "Second").unwrap();
    let (mut app, view, _, calls) = with_dialog(vec![
        FileDialogChoice::Selected(first.clone()),
        FileDialogChoice::Selected(second.clone()),
    ]);
    open(&mut app);
    edit(&mut app, " edited");
    open(&mut app);
    choose(&mut app, "Save");
    assert_eq!(calls.get(), 2);
    // A newly created view starts with its cursor at position zero.
    assert_eq!(std::fs::read_to_string(&first).unwrap(), " editedFirst");
    assert_eq!(
        app.workspace
            .document(bound(&app, view))
            .unwrap()
            .text()
            .join("\n"),
        "Second"
    );
    for path in [first, second] {
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn missing_and_non_utf8_files_leave_the_original_document_open() {
    for invalid_utf8 in [false, true] {
        let source = temporary("bad.txt");
        if invalid_utf8 {
            std::fs::write(&source, [0xff, 0xfe]).unwrap();
        }
        let (mut app, view, old, _) = with_dialog(vec![FileDialogChoice::Selected(source.clone())]);
        edit(&mut app, "Keep");
        open(&mut app);
        choose(&mut app, "Don't Save");
        assert_eq!(bound(&app, view), old);
        assert_eq!(
            app.workspace.document(old).unwrap().text().join("\n"),
            "Keep"
        );
        assert!(app.ui_tree.top_popup().is_some());
        if invalid_utf8 {
            std::fs::remove_file(source).unwrap();
        }
    }
}

#[test]
fn headless_open_uses_the_tui_path_and_open_button() {
    let source = temporary("fallback-open.txt");
    std::fs::write(&source, "Fallback").unwrap();
    let (mut app, view, _, calls) = with_dialog(vec![FileDialogChoice::Unavailable]);
    open(&mut app);
    assert!(
        app.ui_tree
            .nodes()
            .any(|node| matches!(&node.content,UiContent::Text {text,..} if text=="Open"))
    );
    input(
        &mut app,
        Event::Paste(source.to_string_lossy().into_owned()),
    );
    input(
        &mut app,
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
    );
    assert_eq!(calls.get(), 1);
    assert_eq!(
        app.workspace
            .document(bound(&app, view))
            .unwrap()
            .text()
            .join("\n"),
        "Fallback"
    );
    std::fs::remove_file(source).unwrap();
}

#[test]
fn document_changed_during_confirmation_is_not_replaced() {
    let (mut app, view, old, calls) = with_dialog(vec![]);
    edit(&mut app, "Before");
    open(&mut app);
    edit(&mut app, " after");
    choose(&mut app, "Don't Save");
    assert_eq!(calls.get(), 0);
    assert_eq!(bound(&app, view), old);
    assert_eq!(
        app.workspace.document(old).unwrap().text().join("\n"),
        "Before after"
    );
    assert!(app.ui_tree.top_popup().is_some());
}

#[test]
fn failed_save_prevents_open_and_cancelled_open_keeps_successful_save() {
    let invalid = temporary("missing-dir").join("file.txt");
    let (mut app, view, old, calls) = with_dialog(vec![FileDialogChoice::Selected(invalid)]);
    edit(&mut app, "Keep");
    open(&mut app);
    choose(&mut app, "Save");
    assert_eq!(calls.get(), 1);
    assert_eq!(bound(&app, view), old);
    assert!(app.ui_tree.top_popup().is_some());

    let saved = temporary("save-before-cancel.txt");
    let (mut app, view, old, calls) = with_dialog(vec![
        FileDialogChoice::Selected(saved.clone()),
        FileDialogChoice::Cancelled,
    ]);
    edit(&mut app, "Saved");
    open(&mut app);
    choose(&mut app, "Save");
    assert_eq!(calls.get(), 2);
    assert_eq!(bound(&app, view), old);
    assert!(app.ui_tree.top_popup().is_none());
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "Saved");
    let status = app
        .document_files
        .process(
            &DocumentRequest {
                token: 0,
                editor: view,
                operation: DocumentOperation::Inspect,
            },
            &mut app.workspace,
            &mut app.ui_tree,
        )
        .unwrap();
    assert!(!status.dirty);
    std::fs::remove_file(saved).unwrap();
}
