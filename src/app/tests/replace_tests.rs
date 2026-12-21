use super::{
    new_document_tests::{edit, pump, with_tabs},
    tab_overflow_tests::{caption, frame, run},
    text_input_tests::{click_control, key, replace},
};
use crate::{
    app::App,
    contracts::{UiContent, UiNodeId, UiParent},
    tui::popups::PopupInput,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn fields(app: &App) -> Vec<UiNodeId> {
    app.ui_tree
        .paint_order()
        .into_iter()
        .filter(|id| {
            matches!(
                app.ui_tree.node(*id).unwrap().content,
                UiContent::TextInput { .. }
            )
        })
        .collect()
}
fn fill(app: &mut App, router: &mut PopupInput, index: usize, text: &str) {
    let id = fields(app)[index];
    click_control(app, router, id);
    replace(app, router, text);
}
fn choose(app: &mut App, router: &mut PopupInput, text: &str) {
    let id = action(app, text);
    click_control(app, router, id);
}
fn action(app: &App, text: &str) -> UiNodeId {
    app.ui_tree
        .nodes()
        .find_map(|node| {
            if !matches!(&node.content,UiContent::Text{text:value,..} if value==text) {
                return None;
            }
            let UiParent::Node(parent) = app.ui_tree.parent(node.id)? else {
                return None;
            };
            matches!(app.ui_tree.node(parent)?.content, UiContent::Button { .. }).then_some(parent)
        })
        .unwrap()
}
fn assert_title(app: &App, expected: &str) {
    let root = app.ui_tree.top_popup().unwrap();
    let UiContent::Dialog {
        header: Some(header),
        ..
    } = app.ui_tree.node(root).unwrap().content
    else {
        panic!("Expected window header");
    };
    assert!(app.ui_tree.children(header).unwrap().iter().any(|id|matches!(&app.ui_tree.node(*id).unwrap().content,UiContent::Text{text,..} if text==expected)));
}
fn contents(app: &App, doc: u64) -> String {
    app.workspace.document(doc).unwrap().text().join("\n")
}

#[test]
fn multiline_find_accepts_paste_enter_and_prefills_a_multiline_selection() {
    let (mut app, _, doc, _) = with_tabs(vec![]);
    edit(&mut app, "é\nx");
    run(&mut app, "editor.select_all");
    run(&mut app, "editor.find");
    let field = fields(&app)[0];
    assert!(
        matches!(&app.ui_tree.node(field).unwrap().content,UiContent::TextInput{text,cursor:3,anchor:0} if text=="é\nx")
    );
    caption(&app, "1 / 1");
    let mut router = PopupInput::default();
    fill(&mut app, &mut router, 0, "é");
    key(&mut app, &mut router, KeyCode::End, KeyModifiers::NONE);
    key(&mut app, &mut router, KeyCode::Enter, KeyModifiers::NONE);
    key(
        &mut app,
        &mut router,
        KeyCode::Char('x'),
        KeyModifiers::NONE,
    );
    caption(&app, "1 / 1");
    let state = app.editor_controls.active_state(&app.workspace).unwrap();
    assert_eq!((state.anchor, state.position), (0, 3));
    assert_eq!(contents(&app, doc), "é\nx");
}

#[test]
fn enter_and_shift_enter_insert_lines_in_replacement_without_changing_the_document() {
    let (mut app, _, doc, _) = with_tabs(vec![]);
    edit(&mut app, "original");
    pump(&mut app);
    run(&mut app, "editor.replace");
    let mut router = PopupInput::default();
    fill(&mut app, &mut router, 0, "original");
    fill(&mut app, &mut router, 1, "first");
    key(&mut app, &mut router, KeyCode::Enter, KeyModifiers::NONE);
    key(&mut app, &mut router, KeyCode::Enter, KeyModifiers::SHIFT);
    let replacement = fields(&app)[1];
    assert!(
        matches!(&app.ui_tree.node(replacement).unwrap().content,UiContent::TextInput{text,..} if text=="first\n\n")
    );
    assert_eq!(contents(&app, doc), "original");
    choose(&mut app, &mut router, "Replace");
    assert_eq!(contents(&app, doc), "first\n\n");
}

#[test]
fn replace_current_then_all_support_multiline_text_and_separate_atomic_undo_steps() {
    let (mut app, _, doc, _) = with_tabs(vec![]);
    let original = "start é\nx then é\nx end";
    edit(&mut app, original);
    pump(&mut app);
    run(&mut app, "editor.replace");
    let mut router = PopupInput::default();
    fill(&mut app, &mut router, 0, "é\nx");
    fill(&mut app, &mut router, 1, "A\r\nB\r\n");
    choose(&mut app, &mut router, "Replace");
    assert_eq!(contents(&app, doc), "start A\nB\n then é\nx end");
    caption(&app, "Replaced 1 match");
    let state = app.editor_controls.active_state(&app.workspace).unwrap();
    assert_eq!((state.anchor, state.position), (16, 19));
    choose(&mut app, &mut router, "Replace All");
    assert_eq!(contents(&app, doc), "start A\nB\n then A\nB\n end");
    caption(&app, "No matches");
    choose(&mut app, &mut router, "Close");
    run(&mut app, "editor.undo");
    assert_eq!(contents(&app, doc), "start A\nB\n then é\nx end");
    run(&mut app, "editor.undo");
    assert_eq!(contents(&app, doc), original);
    run(&mut app, "editor.redo");
    run(&mut app, "editor.redo");
    assert_eq!(contents(&app, doc), "start A\nB\n then A\nB\n end");
}

#[test]
fn replace_all_respects_case_can_delete_matches_and_undoes_every_replacement_together() {
    let (mut app, _, doc, _) = with_tabs(vec![]);
    edit(&mut app, "Cat\ncat\nCAT");
    pump(&mut app);
    run(&mut app, "editor.replace");
    let mut router = PopupInput::default();
    fill(&mut app, &mut router, 0, "cat");
    choose(&mut app, &mut router, "[ ] Match case");
    choose(&mut app, &mut router, "Replace All");
    assert_eq!(contents(&app, doc), "Cat\n\nCAT");
    choose(&mut app, &mut router, "[x] Match case");
    fill(&mut app, &mut router, 1, "dog\nend");
    let version = app.workspace.document(doc).unwrap().version();
    choose(&mut app, &mut router, "Replace All");
    assert_eq!(contents(&app, doc), "dog\nend\n\ndog\nend");
    assert_eq!(app.workspace.document(doc).unwrap().version(), version + 1);
    caption(&app, "Replaced 2 matches");
    choose(&mut app, &mut router, "Close");
    run(&mut app, "editor.undo");
    assert_eq!(contents(&app, doc), "Cat\n\nCAT");
}

#[test]
fn ctrl_h_opens_replace_and_ctrl_f_h_open_separate_windows_without_losing_drafts() {
    let (mut app, _, _, _) = with_tabs(vec![]);
    edit(&mut app, "Needle");
    let rectangles = frame(&mut app, 100, 30);
    let mut clipboard = crate::command_system::tests::support::MemoryClipboard::default();
    let event = KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL);
    let handled = crate::tui::shortcuts::key_chords_with_base(event, None).find_map(|chord| {
        crate::command_system::dispatch_shortcut(
            &app.command_system,
            &chord,
            false,
            &mut crate::command_system::CommandContext {
                editors: &mut app.editor_controls,
                workspace: &mut app.workspace,
                clipboard: &mut clipboard,
                rectangles: &rectangles,
            },
        )
    });
    assert!(handled.is_some());
    pump(&mut app);
    let root = app.ui_tree.top_popup().unwrap();
    assert_title(&app, "Replace");
    assert_eq!(fields(&app).len(), 2);
    let mut router = PopupInput::default();
    fill(&mut app, &mut router, 0, "needle");
    fill(&mut app, &mut router, 1, "replacement\ntext");
    key(
        &mut app,
        &mut router,
        KeyCode::Char('f'),
        KeyModifiers::CONTROL,
    );
    assert_eq!(fields(&app).len(), 1);
    assert_title(&app, "Find");
    let find_root = app.ui_tree.top_popup().unwrap();
    assert_ne!(find_root, root);
    assert!(app.ui_tree.node(root).is_none());
    let query = fields(&app)[0];
    assert!(
        matches!(&app.ui_tree.node(query).unwrap().content,UiContent::TextInput{text,..} if text=="needle")
    );
    key(
        &mut app,
        &mut router,
        KeyCode::Char('h'),
        KeyModifiers::CONTROL,
    );
    assert_title(&app, "Replace");
    assert_eq!(fields(&app).len(), 2);
    assert_title(&app, "Replace");
    assert_ne!(app.ui_tree.top_popup(), Some(find_root));
    assert!(app.ui_tree.node(find_root).is_none());
    let replacement = fields(&app)[1];
    assert!(
        matches!(&app.ui_tree.node(replacement).unwrap().content,UiContent::TextInput{text,..} if text=="replacement\ntext")
    );
    choose(&mut app, &mut router, "Close");
    run(&mut app, "editor.replace");
    let replacement = fields(&app)[1];
    assert!(
        matches!(&app.ui_tree.node(replacement).unwrap().content,UiContent::TextInput{text,..} if text=="replacement\ntext")
    );
}

#[test]
fn replace_window_separates_fields_and_button_rows_by_one_empty_terminal_line() {
    let (mut app, _, _, _) = with_tabs(vec![]);
    pump(&mut app);
    run(&mut app, "editor.replace");
    assert_title(&app, "Replace");
    let rectangles = frame(&mut app, 100, 30);
    let fields = fields(&app);
    assert_eq!(
        rectangles[&fields[1]].y,
        rectangles[&fields[0]].bottom() + 1
    );
    assert_eq!(
        rectangles[&action(&app, "Replace")].y,
        rectangles[&action(&app, "Next")].bottom() + 1
    );
    assert_eq!(
        rectangles[&action(&app, "Replace All")].y,
        rectangles[&action(&app, "Replace")].y
    );
    let mut router = PopupInput::default();
    choose(&mut app, &mut router, "Close");
    run(&mut app, "editor.find");
    assert_title(&app, "Find");
    assert_eq!(
        app.ui_tree
            .nodes()
            .filter(|node| matches!(node.content, UiContent::TextInput { .. }))
            .count(),
        1
    );
    assert!(
        !app.ui_tree
            .nodes()
            .any(|node| matches!(&node.content,UiContent::Text{text,..} if text=="Replace All"))
    );
}

#[test]
fn failed_callbacks_and_removed_owners_discard_queued_replacements() {
    let (mut app, view, doc, _) = with_tabs(vec![]);
    edit(&mut app, "original");
    pump(&mut app);
    let version = app.workspace.document(doc).unwrap().version();
    app.plugins_system.execute_test_script(&format!(r#"
        owner=editor.create_text('Replace owner',{{region='bottom'}})
        calls=0
        function replace_text()
            editor.documents.replace({{owner=owner,view={view},document_id={doc},version={version},query='original',replacement='wrong',match_case=true}},function() calls=calls+1 end)
        end
        editor.register_command('test.failed_replace',function() replace_text(); error('cancel requests') end)
    "#,view=view.0)).unwrap();
    pump(&mut app);
    run(&mut app, "test.failed_replace");
    assert_eq!(contents(&app, doc), "original");
    app.plugins_system
        .execute_test_script("assert(calls==0); replace_text(); editor.remove(owner)")
        .unwrap();
    pump(&mut app);
    assert_eq!(contents(&app, doc), "original");
    app.plugins_system
        .execute_test_script("assert(calls==0)")
        .unwrap();
}
