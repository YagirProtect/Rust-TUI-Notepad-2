use super::new_document_tests::{choose, edit, input, pump, temporary, with_dialog};
use crate::{
    app::App,
    contracts::{UiCommand, UiContent, UiNodeId, UiParent, UiRegion},
    platform::FileDialogChoice,
};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;

fn exit(app: &mut App) {
    app.command_system
        .borrow_mut()
        .enqueue("app.exit".into())
        .unwrap();
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 100, 30));
    app.execute_queued_commands(&rects);
    pump(app);
}

#[test]
fn clean_exit_finishes_without_prompt_and_escape_uses_the_same_workflow() {
    let (mut app, _, _, _) = with_dialog(vec![]);
    exit(&mut app);
    assert!(app.exit_requested);
    assert!(app.ui_tree.top_popup().is_none());
    let (mut app, _, _, _) = with_dialog(vec![]);
    edit(&mut app, "Unsaved");
    app.plugins_system.request_exit();
    pump(&mut app);
    assert!(!app.exit_requested);
    assert!(app.ui_tree.top_popup().is_some());
}

#[test]
fn cancel_escape_and_cross_cancel_exit_without_changing_text_or_history() {
    for choice in ["Cancel", "×", "escape"] {
        let (mut app, _, id, _) = with_dialog(vec![]);
        edit(&mut app, "Keep");
        exit(&mut app);
        if choice == "escape" {
            input(
                &mut app,
                Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            );
        } else {
            choose(&mut app, choice);
        }
        assert!(!app.exit_requested);
        assert!(app.ui_tree.top_popup().is_none());
        assert_eq!(
            app.workspace.document(id).unwrap().text().join("\n"),
            "Keep"
        );
        exit(&mut app);
        assert!(app.ui_tree.top_popup().is_some());
    }
}

#[test]
fn discard_exits_but_does_not_mutate_documents() {
    let (mut app, _, id, _) = with_dialog(vec![]);
    edit(&mut app, "Keep until shutdown");
    exit(&mut app);
    choose(&mut app, "Don't Save");
    assert!(app.exit_requested);
    assert_eq!(
        app.workspace.document(id).unwrap().text().join("\n"),
        "Keep until shutdown"
    );
}

#[test]
fn successful_save_exits_and_native_cancel_or_write_error_prevents_exit() {
    let path = temporary("exit-save.txt");
    let (mut app, _, _, calls) = with_dialog(vec![FileDialogChoice::Selected(path.clone())]);
    edit(&mut app, "Saved on exit 🦀");
    exit(&mut app);
    choose(&mut app, "Save");
    assert!(app.exit_requested);
    assert_eq!(calls.get(), 1);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "Saved on exit 🦀");
    std::fs::remove_file(path).unwrap();
    for choice in [
        FileDialogChoice::Cancelled,
        FileDialogChoice::Selected(temporary("missing").join("file.txt")),
    ] {
        let (mut app, _, id, _) = with_dialog(vec![choice]);
        edit(&mut app, "Keep");
        exit(&mut app);
        choose(&mut app, "Save");
        assert!(!app.exit_requested);
        assert_eq!(
            app.workspace.document(id).unwrap().text().join("\n"),
            "Keep"
        );
    }
}

#[test]
fn headless_path_input_can_cancel_or_save_before_exit() {
    for save in [false, true] {
        let path = temporary("headless-exit.txt");
        let (mut app, _, _, _) = with_dialog(vec![FileDialogChoice::Unavailable]);
        edit(&mut app, "Text");
        exit(&mut app);
        choose(&mut app, "Save");
        if save {
            input(&mut app, Event::Paste(path.to_string_lossy().into_owned()));
            input(
                &mut app,
                Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            );
            assert!(app.exit_requested);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "Text");
            std::fs::remove_file(path).unwrap();
        } else {
            input(
                &mut app,
                Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            );
            assert!(!app.exit_requested);
            assert!(!path.exists());
        }
    }
}

#[test]
fn shared_views_prompt_once_but_unreferenced_documents_are_also_checked() {
    let (mut app, view, _, _) = with_dialog(vec![]);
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
    exit(&mut app);
    choose(&mut app, "Don't Save");
    assert!(app.exit_requested);

    let (mut app, _, _, _) = with_dialog(vec![]);
    edit(&mut app, "First");
    app.workspace.create_document_with_text("No view");
    exit(&mut app);
    choose(&mut app, "Don't Save");
    assert!(!app.exit_requested);
    assert!(app.ui_tree.top_popup().is_some());
    choose(&mut app, "Cancel");
    assert!(!app.exit_requested);
    exit(&mut app);
    choose(&mut app, "Don't Save");
    choose(&mut app, "Don't Save");
    assert!(app.exit_requested);
}

#[test]
fn changing_or_adding_a_document_during_confirmation_prevents_exit() {
    for create in [false, true] {
        let (mut app, _, _, _) = with_dialog(vec![]);
        edit(&mut app, "Before");
        exit(&mut app);
        if create {
            app.workspace.create_document_with_text("New");
        } else {
            edit(&mut app, " after");
        }
        choose(&mut app, "Don't Save");
        assert!(!app.exit_requested);
        assert!(app.ui_tree.top_popup().is_some());
    }
}

#[test]
fn repeated_exit_requests_do_not_open_duplicate_confirmations() {
    let (mut app, _, _, _) = with_dialog(vec![]);
    edit(&mut app, "Text");
    exit(&mut app);
    exit(&mut app);
    assert_eq!(
        app.ui_tree
            .nodes()
            .filter(|node| matches!(node.content, UiContent::Dialog { .. }))
            .count(),
        1
    );
}

#[test]
fn settings_opens_a_window_and_does_not_request_exit() {
    let (mut app, _, _, _) = with_dialog(vec![]);
    app.command_system
        .borrow_mut()
        .enqueue("app.settings".into())
        .unwrap();
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 100, 30));
    app.execute_queued_commands(&rects);
    pump(&mut app);
    assert!(!app.exit_requested);
    assert!(
        app.ui_tree
            .nodes()
            .any(|node| matches!(&node.content,UiContent::Text {text,..} if text=="Settings"))
    );
    assert!(app.ui_tree.top_popup().is_some());
}

#[test]
fn exit_saves_all_documents_including_one_without_a_view() {
    let first = temporary("exit-first.txt");
    let second = temporary("exit-second.txt");
    let (mut app, _, _, calls) = with_dialog(vec![
        FileDialogChoice::Selected(first.clone()),
        FileDialogChoice::Selected(second.clone()),
    ]);
    edit(&mut app, "Visible");
    app.workspace.create_document_with_text("Without a view");
    exit(&mut app);
    choose(&mut app, "Save");
    assert!(!app.exit_requested);
    choose(&mut app, "Save");
    assert!(app.exit_requested);
    assert_eq!(calls.get(), 2);
    let mut contents = vec![
        std::fs::read_to_string(&first).unwrap(),
        std::fs::read_to_string(&second).unwrap(),
    ];
    contents.sort();
    assert_eq!(contents, vec!["Visible", "Without a view"]);
    for path in [first, second] {
        std::fs::remove_file(path).unwrap();
    }
}
