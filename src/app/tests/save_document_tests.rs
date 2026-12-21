use super::new_document_tests::{bound, choose, edit, input, pump, temporary, with_dialog};
use crate::{
    app::App,
    contracts::UiNodeId,
    document_files::{DocumentOperation, DocumentRequest, DocumentStatus},
    platform::FileDialogChoice,
};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;

fn run(app: &mut App, name: &str) {
    app.command_system
        .borrow_mut()
        .enqueue(name.into())
        .unwrap();
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 100, 30));
    app.execute_queued_commands(&rects);
    pump(app);
}
fn status(app: &mut App, view: UiNodeId) -> DocumentStatus {
    app.document_files
        .process(
            &DocumentRequest {
                token: 0,
                editor: view,
                operation: DocumentOperation::Inspect,
            },
            &mut app.workspace,
            &mut app.ui_tree,
        )
        .unwrap()
}

#[test]
fn save_untitled_keeps_identity_cursor_selection_and_undo_then_uses_the_known_path() {
    let path = temporary("save.txt");
    let (mut app, view, id, calls) = with_dialog(vec![FileDialogChoice::Selected(path.clone())]);
    edit(&mut app, "Original 🦀");
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 100, 30));
    app.editor_controls.handle_key(
        KeyEvent::new(KeyCode::Left, KeyModifiers::SHIFT),
        &mut app.workspace,
        &rects,
    );
    let before = app
        .editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rects, true)[&view]
        .clone();
    let version = app.workspace.document(id).unwrap().version();
    run(&mut app, "file.save");
    assert_eq!(bound(&app, view), id);
    assert_eq!(calls.get(), 1);
    assert_eq!(app.workspace.document(id).unwrap().version(), version);
    assert_eq!(
        app.editor_controls
            .snapshots(&app.ui_tree, &app.workspace, &rects, true)[&view],
        before
    );
    assert!(!status(&mut app, view).dirty);
    app.workspace
        .document_mut(id)
        .unwrap()
        .transaction_undo()
        .unwrap();
    assert!(status(&mut app, view).dirty);
    app.workspace
        .document_mut(id)
        .unwrap()
        .transaction_redo()
        .unwrap();
    assert!(!status(&mut app, view).dirty);
    // Saving again must not open another native dialog.
    run(&mut app, "file.save");
    assert_eq!(calls.get(), 1);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "Original 🦀");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn save_as_changes_the_path_without_changing_the_document_or_original_file() {
    let first = temporary("first-save.txt");
    let second = temporary("second-save.txt");
    let (mut app, view, id, calls) = with_dialog(vec![
        FileDialogChoice::Selected(first.clone()),
        FileDialogChoice::Selected(second.clone()),
    ]);
    edit(&mut app, "First");
    run(&mut app, "file.save");
    edit(&mut app, " second");
    run(&mut app, "file.save_as");
    assert_eq!(bound(&app, view), id);
    assert_eq!(calls.get(), 2);
    assert_eq!(std::fs::read_to_string(&first).unwrap(), "First");
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "First second");
    edit(&mut app, " third");
    run(&mut app, "file.save");
    assert_eq!(calls.get(), 2);
    assert_eq!(
        std::fs::read_to_string(&second).unwrap(),
        "First second third"
    );
    assert_eq!(
        status(&mut app, view).path,
        Some(second.to_string_lossy().into_owned())
    );
    for path in [first, second] {
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn cancelling_save_as_preserves_old_path_and_dirty_state() {
    let path = temporary("cancel-save-as.txt");
    let (mut app, view, id, calls) = with_dialog(vec![
        FileDialogChoice::Selected(path.clone()),
        FileDialogChoice::Cancelled,
    ]);
    edit(&mut app, "Before");
    run(&mut app, "file.save");
    edit(&mut app, " after");
    run(&mut app, "file.save_as");
    assert_eq!(bound(&app, view), id);
    assert!(status(&mut app, view).dirty);
    assert!(app.ui_tree.top_popup().is_none());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "Before");
    run(&mut app, "file.save");
    assert_eq!(calls.get(), 2);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "Before after");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn failed_save_as_preserves_the_previous_binding_and_can_be_retried_with_save() {
    let path = temporary("old-binding.txt");
    let missing = temporary("missing-dir").join("file.txt");
    let (mut app, view, id, calls) = with_dialog(vec![
        FileDialogChoice::Selected(path.clone()),
        FileDialogChoice::Selected(missing),
    ]);
    edit(&mut app, "Before");
    run(&mut app, "file.save");
    edit(&mut app, " after");
    run(&mut app, "file.save_as");
    assert_eq!(bound(&app, view), id);
    assert!(status(&mut app, view).dirty);
    assert_eq!(
        status(&mut app, view).path,
        Some(path.to_string_lossy().into_owned())
    );
    choose(&mut app, "Close");
    run(&mut app, "file.save");
    assert_eq!(calls.get(), 2);
    assert!(!status(&mut app, view).dirty);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "Before after");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn headless_save_as_uses_a_new_path_and_keeps_the_document_open() {
    let first = temporary("native-before-fallback.txt");
    let second = temporary("fallback-save-as.txt");
    let (mut app, view, id, calls) = with_dialog(vec![
        FileDialogChoice::Selected(first.clone()),
        FileDialogChoice::Unavailable,
    ]);
    edit(&mut app, "Text");
    run(&mut app, "file.save");
    run(&mut app, "file.save_as");
    input(
        &mut app,
        Event::Paste(second.to_string_lossy().into_owned()),
    );
    input(
        &mut app,
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
    );
    assert_eq!(calls.get(), 2);
    assert_eq!(bound(&app, view), id);
    assert_eq!(
        status(&mut app, view).path,
        Some(second.to_string_lossy().into_owned())
    );
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "Text");
    for path in [first, second] {
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn empty_document_can_be_saved_and_save_as_can_confirm_an_existing_destination() {
    let first = temporary("empty.txt");
    let second = temporary("existing.txt");
    std::fs::write(&second, "Old longer contents").unwrap();
    let (mut app, view, id, _) = with_dialog(vec![
        FileDialogChoice::Selected(first.clone()),
        FileDialogChoice::Selected(second.clone()),
    ]);
    run(&mut app, "file.save");
    assert_eq!(std::fs::read(&first).unwrap(), Vec::<u8>::new());
    edit(&mut app, "New");
    run(&mut app, "file.save_as");
    assert_eq!(bound(&app, view), id);
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "New");
    for path in [first, second] {
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn ctrl_s_and_ctrl_shift_s_resolve_to_distinct_commands() {
    use crate::command_system::{
        CommandContext, dispatch_shortcut, tests::support::MemoryClipboard,
    };
    let first = temporary("shortcut-save.txt");
    let second = temporary("shortcut-save-as.txt");
    let (mut app, view, id, calls) = with_dialog(vec![
        FileDialogChoice::Selected(first.clone()),
        FileDialogChoice::Selected(second.clone()),
    ]);
    edit(&mut app, "Shortcuts");
    for key in ["Ctrl+S", "Ctrl+Shift+S"] {
        let rects = app
            .layout_engine
            .compute(&app.ui_tree, Rect::new(0, 0, 100, 30));
        assert!(
            dispatch_shortcut(
                &app.command_system,
                &key.parse().unwrap(),
                false,
                &mut CommandContext {
                    editors: &mut app.editor_controls,
                    workspace: &mut app.workspace,
                    clipboard: &mut MemoryClipboard::default(),
                    rectangles: &rects,
                }
            )
            .is_some()
        );
        pump(&mut app);
    }
    assert_eq!(calls.get(), 2);
    assert_eq!(bound(&app, view), id);
    assert_eq!(
        status(&mut app, view).path,
        Some(second.to_string_lossy().into_owned())
    );
    for path in [first, second] {
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn text_changed_while_save_path_prompt_is_open_is_not_written() {
    let path = temporary("stale-save.txt");
    let (mut app, view, id, _) = with_dialog(vec![FileDialogChoice::Unavailable]);
    edit(&mut app, "Before");
    run(&mut app, "file.save");
    edit(&mut app, " after");
    input(&mut app, Event::Paste(path.to_string_lossy().into_owned()));
    input(
        &mut app,
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
    );
    assert!(!path.exists());
    assert_eq!(bound(&app, view), id);
    assert!(status(&mut app, view).dirty);
    assert!(app.ui_tree.top_popup().is_some());
}
