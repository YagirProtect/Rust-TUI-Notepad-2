use crate::{
    app::App,
    contracts::{UiContent, UiEvent, UiNodeId, UiParent},
    tui::popups::PopupInput,
};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use std::time::Instant;

pub(super) fn setup() -> (App, UiNodeId, u64) {
    let app = App::with_source(include_str!("document_commands.lua")).unwrap();
    let (view, doc) = app
        .ui_tree
        .nodes()
        .find_map(|node| match node.content {
            UiContent::Editor {
                document_id: Some(id),
            } => Some((node.id, id)),
            _ => None,
        })
        .unwrap();
    (app, view, doc)
}
pub(super) fn pump(app: &mut App) {
    for _ in 0..3 {
        app.update_lua_ui(Instant::now());
    }
}
pub(super) fn edit(app: &mut App, text: &str) {
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 100, 30));
    assert!(
        app.editor_controls
            .handle_paste(text, &mut app.workspace, &rects)
    );
}
fn new(app: &mut App) {
    app.command_system
        .borrow_mut()
        .enqueue("file.new".into())
        .unwrap();
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 100, 30));
    app.execute_queued_commands(&rects);
    pump(app);
}
pub(super) fn choose(app: &mut App, label: &str) {
    let root = app.ui_tree.top_popup().unwrap();
    let text = app
        .ui_tree
        .nodes()
        .find(|node| {
            app.ui_tree.is_descendant(node.id, root)
                && matches!(&node.content,UiContent::Text {text,..} if text==label)
        })
        .unwrap()
        .id;
    let Some(UiParent::Node(id)) = app.ui_tree.parent(text) else {
        panic!()
    };
    app.plugins_system.handle_ui_event(&UiEvent::ActionInvoked {
        id,
        action: "click".into(),
    });
    pump(app);
}
pub(super) fn input(app: &mut App, event: Event) {
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 100, 30));
    let result = PopupInput::default().handle_event(&event, &mut app.ui_tree, &rects);
    assert!(result.consumed);
    if let Some(action) = result.action {
        app.plugins_system.handle_ui_event(&action);
    }
    app.sync_ui_controls();
    pump(app);
}
pub(super) fn bound(app: &App, view: UiNodeId) -> u64 {
    match app.ui_tree.node(view).unwrap().content {
        UiContent::Editor {
            document_id: Some(id),
        } => id,
        _ => panic!(),
    }
}
pub(super) fn temporary(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "notepad2-new-{}-{}-{name}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

#[test]
fn clean_new_and_undo_to_empty_do_not_prompt() {
    let (mut app, view, old) = setup();
    edit(&mut app, "temporary");
    app.workspace
        .document_mut(old)
        .unwrap()
        .transaction_undo()
        .unwrap();
    new(&mut app);
    assert!(app.ui_tree.top_popup().is_none());
    assert_ne!(bound(&app, view), old);
    assert!(app.workspace.document(old).is_none());
    let second = bound(&app, view);
    new(&mut app);
    assert_ne!(bound(&app, view), second);
}

#[test]
fn cancel_escape_and_cross_preserve_the_document_and_its_history() {
    for mode in ["Cancel", "escape", "×"] {
        let (mut app, view, old) = setup();
        edit(&mut app, "Unsaved 🦀\ntext");
        let version = app.workspace.document(old).unwrap().version();
        new(&mut app);
        if mode == "escape" {
            input(
                &mut app,
                Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            );
        } else {
            choose(&mut app, mode);
        }
        assert_eq!(bound(&app, view), old);
        assert_eq!(app.workspace.document(old).unwrap().version(), version);
        assert_eq!(
            app.workspace.document(old).unwrap().text().join("\n"),
            "Unsaved 🦀\ntext"
        );
        assert!(app.ui_tree.top_popup().is_none());
        // Cancellation releases the guard against concurrent New requests.
        new(&mut app);
        assert!(app.ui_tree.top_popup().is_some());
    }
}

#[test]
fn discard_rebinds_the_view_and_resets_cursor_and_undo() {
    let (mut app, view, old) = setup();
    edit(&mut app, "Unsaved");
    new(&mut app);
    choose(&mut app, "Don't Save");
    let id = bound(&app, view);
    assert_ne!(id, old);
    assert_eq!(app.workspace.document(id).unwrap().text(), &[String::new()]);
    app.workspace
        .document_mut(id)
        .unwrap()
        .transaction_undo()
        .unwrap();
    assert_eq!(app.workspace.document(id).unwrap().version(), 0);
    let rects = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 100, 30));
    let snapshots = app
        .editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rects, true);
    assert_eq!(snapshots[&view].cursor, Some((0, 0)));
}

#[test]
fn save_untitled_writes_exact_text_before_creating_new_and_path_cancel_preserves_it() {
    let (mut app, view, old) = setup();
    edit(&mut app, "Unicode 🦀\nстрока");
    new(&mut app);
    choose(&mut app, "Save");
    input(
        &mut app,
        Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
    );
    assert_eq!(bound(&app, view), old);
    new(&mut app);
    choose(&mut app, "Save");
    let path = temporary("unicode.txt");
    input(&mut app, Event::Paste(path.to_string_lossy().into_owned()));
    input(
        &mut app,
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
    );
    assert_ne!(bound(&app, view), old);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "Unicode 🦀\nстрока"
    );
    std::fs::remove_file(path).unwrap();
    assert!(app.ui_tree.top_popup().is_none());
}

#[test]
fn write_failure_and_existing_file_never_discard_the_document() {
    for existing in [false, true] {
        let (mut app, view, old) = setup();
        edit(&mut app, "Unsaved");
        new(&mut app);
        choose(&mut app, "Save");
        let path = temporary("destination");
        let destination = if existing {
            std::fs::write(&path, "original").unwrap();
            path.clone()
        } else {
            path.join("missing-folder/file.txt")
        };
        input(
            &mut app,
            Event::Paste(destination.to_string_lossy().into_owned()),
        );
        input(
            &mut app,
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        );
        assert_eq!(bound(&app, view), old);
        assert_eq!(
            app.workspace.document(old).unwrap().text().join("\n"),
            "Unsaved"
        );
        assert!(app.ui_tree.top_popup().is_some());
        if existing {
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "original");
            std::fs::remove_file(path).unwrap();
        }
    }
}

#[test]
fn changed_document_is_rechecked_and_repeated_new_opens_only_one_prompt() {
    let (mut app, view, old) = setup();
    edit(&mut app, "before");
    new(&mut app);
    new(&mut app);
    assert_eq!(
        app.ui_tree
            .nodes()
            .filter(|node| matches!(node.content, UiContent::Dialog { .. }))
            .count(),
        1
    );
    edit(&mut app, " after");
    choose(&mut app, "Don't Save");
    assert_eq!(bound(&app, view), old);
    assert_eq!(
        app.workspace.document(old).unwrap().text().join("\n"),
        "before after"
    );
    assert!(app.ui_tree.top_popup().is_some());
}

#[test]
fn new_preserves_other_views_and_saved_state_tracks_undo_and_redo_by_content() {
    use crate::contracts::{UiCommand, UiParent, UiRegion};
    use crate::document_files::{DocumentOperation, DocumentRequest};
    let (mut app, view, old) = setup();
    edit(&mut app, "Saved text");
    let mut other = app.ui_tree.node(view).unwrap().clone();
    other.id = UiNodeId(1_000_000);
    app.ui_tree
        .apply(UiCommand::Create {
            parent: UiParent::Region(UiRegion::Right),
            node: other,
        })
        .unwrap();
    app.sync_ui_controls();
    new(&mut app);
    choose(&mut app, "Save");
    let path = temporary("shared.txt");
    input(&mut app, Event::Paste(path.to_string_lossy().into_owned()));
    input(
        &mut app,
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
    );
    assert_ne!(bound(&app, view), old);
    assert_eq!(bound(&app, UiNodeId(1_000_000)), old);
    let request = DocumentRequest {
        token: 0,
        editor: UiNodeId(1_000_000),
        operation: DocumentOperation::Inspect,
    };
    assert!(
        !app.document_files
            .process(&request, &mut app.workspace, &mut app.ui_tree)
            .unwrap()
            .dirty
    );
    app.workspace
        .document_mut(old)
        .unwrap()
        .transaction_undo()
        .unwrap();
    assert!(
        app.document_files
            .process(&request, &mut app.workspace, &mut app.ui_tree)
            .unwrap()
            .dirty
    );
    app.workspace
        .document_mut(old)
        .unwrap()
        .transaction_redo()
        .unwrap();
    assert!(
        !app.document_files
            .process(&request, &mut app.workspace, &mut app.ui_tree)
            .unwrap()
            .dirty
    );
    std::fs::remove_file(path).unwrap();
}

struct ScriptedFileDialog {
    responses: std::collections::VecDeque<crate::platform::FileDialogChoice>,
    calls: std::rc::Rc<std::cell::Cell<usize>>,
}

impl crate::platform::FileDialog for ScriptedFileDialog {
    fn choose_open_path(&mut self) -> crate::platform::FileDialogChoice {
        self.calls.set(self.calls.get() + 1);
        self.responses
            .pop_front()
            .expect("Unexpected native open request")
    }
    fn choose_save_path(&mut self) -> crate::platform::FileDialogChoice {
        self.calls.set(self.calls.get() + 1);
        self.responses
            .pop_front()
            .expect("Unexpected native dialog request")
    }
}

pub(super) fn with_dialog(
    responses: Vec<crate::platform::FileDialogChoice>,
) -> (App, UiNodeId, u64, std::rc::Rc<std::cell::Cell<usize>>) {
    with_dialog_source(responses, include_str!("document_commands.lua"))
}

pub(super) fn with_tabs(
    responses: Vec<crate::platform::FileDialogChoice>,
) -> (App, UiNodeId, u64, std::rc::Rc<std::cell::Cell<usize>>) {
    with_dialog_source(
        responses,
        include_str!("../../../plugins/default/plugin.lua"),
    )
}

fn with_dialog_source(
    responses: Vec<crate::platform::FileDialogChoice>,
    source: &str,
) -> (App, UiNodeId, u64, std::rc::Rc<std::cell::Cell<usize>>) {
    let plugins =
        crate::plugins_system::PluginsSystem::from_source(source, "document_commands.lua").unwrap();
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let app = App::with_plugins(
        plugins,
        Box::new(ScriptedFileDialog {
            responses: responses.into(),
            calls: calls.clone(),
        }),
    )
    .unwrap();
    let (view, doc) = app
        .ui_tree
        .nodes()
        .find_map(|node| match node.content {
            UiContent::Editor {
                document_id: Some(id),
            } => Some((node.id, id)),
            _ => None,
        })
        .unwrap();
    (app, view, doc, calls)
}

#[test]
fn native_save_selection_writes_without_opening_the_tui_input() {
    let path = temporary("native-юникод.txt");
    let (mut app, view, old, calls) =
        with_dialog(vec![crate::platform::FileDialogChoice::Selected(
            path.clone(),
        )]);
    edit(&mut app, "Native save 🦀\nстрока");
    new(&mut app);
    choose(&mut app, "Save");
    assert_eq!(calls.get(), 1);
    assert!(app.ui_tree.top_popup().is_none());
    assert_ne!(bound(&app, view), old);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "Native save 🦀\nстрока"
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn native_cancel_preserves_document_and_allows_retry_without_tui_fallback() {
    let (mut app, view, old, calls) = with_dialog(vec![
        crate::platform::FileDialogChoice::Cancelled,
        crate::platform::FileDialogChoice::Cancelled,
    ]);
    edit(&mut app, "Keep this");
    for expected in 1..=2 {
        new(&mut app);
        choose(&mut app, "Save");
        assert_eq!(calls.get(), expected);
        assert_eq!(bound(&app, view), old);
        assert_eq!(
            app.workspace.document(old).unwrap().text().join("\n"),
            "Keep this"
        );
        assert!(app.ui_tree.top_popup().is_none());
    }
}

#[test]
fn unavailable_dialog_uses_tui_path_without_reopening_native_picker() {
    let path = temporary("fallback.txt");
    let (mut app, view, old, calls) =
        with_dialog(vec![crate::platform::FileDialogChoice::Unavailable]);
    edit(&mut app, "Fallback");
    new(&mut app);
    choose(&mut app, "Save");
    assert_eq!(bound(&app, view), old);
    assert!(app.ui_tree.top_popup().is_some());
    input(&mut app, Event::Paste(path.to_string_lossy().into_owned()));
    input(
        &mut app,
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
    );
    assert_eq!(calls.get(), 1);
    assert_ne!(bound(&app, view), old);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "Fallback");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn native_save_confirmation_allows_replacing_an_existing_file() {
    let path = temporary("replace.txt");
    std::fs::write(&path, "Old contents that are longer than the new contents").unwrap();
    let (mut app, view, old, _) = with_dialog(vec![crate::platform::FileDialogChoice::Selected(
        path.clone(),
    )]);
    edit(&mut app, "New 🦀");
    new(&mut app);
    choose(&mut app, "Save");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "New 🦀");
    assert_ne!(bound(&app, view), old);
    assert!(app.ui_tree.top_popup().is_none());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn native_save_error_keeps_the_document_open() {
    let destination = temporary("missing").join("file.txt");
    let (mut app, view, old, _) = with_dialog(vec![crate::platform::FileDialogChoice::Selected(
        destination,
    )]);
    edit(&mut app, "Keep this");
    new(&mut app);
    choose(&mut app, "Save");
    assert_eq!(bound(&app, view), old);
    assert_eq!(
        app.workspace.document(old).unwrap().text().join("\n"),
        "Keep this"
    );
    assert!(app.ui_tree.top_popup().is_some());
}
