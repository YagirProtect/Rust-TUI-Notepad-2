use super::{
    new_document_tests::{edit, pump, with_tabs},
    tab_overflow_tests::{button, caption, frame, run},
    text_input_tests::{click_control, key, replace},
};
use crate::{
    app::App,
    contracts::{UiContent, UiNodeId},
    tui::popups::PopupInput,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn setup(text: &str) -> (App, UiNodeId, u64, PopupInput) {
    let (mut app, view, doc, _) = with_tabs(vec![]);
    edit(&mut app, text);
    pump(&mut app);
    run(&mut app, "editor.find");
    assert!(app.ui_tree.top_popup().is_some());
    (app, view, doc, PopupInput::default())
}
fn field(app: &App) -> UiNodeId {
    app.ui_tree
        .paint_order()
        .into_iter()
        .find(|id| {
            matches!(
                app.ui_tree.node(*id).unwrap().content,
                UiContent::TextInput { .. }
            )
        })
        .unwrap()
}
fn query(app: &mut App, router: &mut PopupInput, value: &str) {
    let input = field(app);
    click_control(app, router, input);
    replace(app, router, value);
}
fn selection(app: &mut App) -> (usize, usize) {
    let state = app.editor_controls.active_state(&app.workspace).unwrap();
    (state.anchor, state.position)
}
fn choose(app: &mut App, router: &mut PopupInput, label: &str) {
    let id = button(app, label);
    click_control(app, router, id);
}

#[test]
fn find_live_query_f3_shift_f3_buttons_and_case_toggle_wrap_matches() {
    let (mut app, _, doc, mut router) = setup("word Word word");
    let version = app.workspace.document(doc).unwrap().version();
    query(&mut app, &mut router, "word");
    assert_eq!(selection(&mut app), (0, 4));
    caption(&app, "1 / 3");
    key(&mut app, &mut router, KeyCode::F(3), KeyModifiers::NONE);
    assert_eq!(selection(&mut app), (5, 9));
    key(&mut app, &mut router, KeyCode::F(3), KeyModifiers::SHIFT);
    assert_eq!(selection(&mut app), (0, 4));
    choose(&mut app, &mut router, "Previous");
    assert_eq!(selection(&mut app), (10, 14));
    choose(&mut app, &mut router, "Next");
    assert_eq!(selection(&mut app), (0, 4));
    choose(&mut app, &mut router, "[ ] Match case");
    caption(&app, "1 / 2");
    choose(&mut app, &mut router, "Next");
    assert_eq!(selection(&mut app), (10, 14));
    assert_eq!(app.workspace.document(doc).unwrap().version(), version);
    choose(&mut app, &mut router, "Close");
    run(&mut app, "editor.undo");
    assert_eq!(app.workspace.document(doc).unwrap().char_count(), 0);
}

#[test]
fn find_handles_unicode_literal_missing_and_empty_queries() {
    let (mut app, _, _, mut router) = setup("🦀 ПрИвЕт привет a.b");
    query(&mut app, &mut router, "привет");
    assert_eq!(selection(&mut app), (2, 8));
    caption(&app, "1 / 2");
    key(&mut app, &mut router, KeyCode::F(3), KeyModifiers::NONE);
    assert_eq!(selection(&mut app), (9, 15));
    replace(&mut app, &mut router, "a.b");
    assert_eq!(selection(&mut app), (16, 19));
    replace(&mut app, &mut router, "a.*b");
    caption(&app, "No matches");
    key(&mut app, &mut router, KeyCode::F(3), KeyModifiers::NONE);
    assert_eq!(selection(&mut app), (16, 19));
    replace(&mut app, &mut router, "");
    caption(&app, "Type to search");
    key(&mut app, &mut router, KeyCode::Esc, KeyModifiers::NONE);
    assert!(app.ui_tree.top_popup().is_none());
}

#[test]
fn find_uses_selected_text_remembers_query_and_avoids_duplicate_windows() {
    let (mut app, _, doc, _) = with_tabs(vec![]);
    edit(&mut app, "é🦀");
    run(&mut app, "editor.select_all");
    run(&mut app, "editor.find");
    let root = app.ui_tree.top_popup().unwrap();
    assert!(
        matches!(&app.ui_tree.node(field(&app)).unwrap().content,UiContent::TextInput{text,..} if text=="é🦀")
    );
    run(&mut app, "editor.find");
    assert_eq!(app.ui_tree.top_popup(), Some(root));
    let mut router = PopupInput::default();
    query(&mut app, &mut router, "remember");
    choose(&mut app, &mut router, "Close");
    // Collapse the selection so reopening uses the remembered query instead of selected text.
    let rectangles = frame(&mut app, 100, 30);
    app.editor_controls.handle_key(
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
        &mut app.workspace,
        &rectangles,
    );
    pump(&mut app);
    run(&mut app, "editor.find");
    assert!(
        matches!(&app.ui_tree.node(field(&app)).unwrap().content,UiContent::TextInput{text,..} if text=="remember")
    );
    assert_eq!(
        app.workspace.document(doc).unwrap().text().join("\n"),
        "é🦀"
    );
}

#[test]
fn find_scrolls_to_the_result_and_refreshes_after_document_changes() {
    let text = format!("{}target", "line\n".repeat(80));
    let (mut app, view, doc, mut router) = setup(&text);
    query(&mut app, &mut router, "target");
    let rectangles = frame(&mut app, 100, 30);
    let snapshots = app
        .editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rectangles, false);
    assert!(snapshots[&view].first_line > 50);
    assert!(!snapshots[&view].selection.is_empty());
    app.workspace
        .document_mut(doc)
        .unwrap()
        .transaction_undo()
        .unwrap();
    app.editor_controls.process_document_changes();
    pump(&mut app);
    caption(&app, "No matches");
    assert_eq!(selection(&mut app), (0, 0));
    // Closing the document releases its search window and subscriptions.
    app.workspace.close_document(doc);
    app.sync_ui_controls();
    pump(&mut app);
    assert!(app.ui_tree.top_popup().is_none());
}

#[test]
fn ctrl_f_shortcut_and_edit_menu_open_the_same_search_window() {
    let (mut app, _, _, _) = with_tabs(vec![]);
    let rectangles = frame(&mut app, 100, 30);
    let mut clipboard = crate::command_system::tests::support::MemoryClipboard::default();
    let key = KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL);
    let handled = crate::tui::shortcuts::key_chords_with_base(key, None).find_map(|chord| {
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
    assert!(app.ui_tree.top_popup().is_some());
    let mut router = PopupInput::default();
    choose(&mut app, &mut router, "Close");
    let edit = button(&app, "Edit");
    super::tab_overflow_tests::click(&mut app, edit, 100, 30);
    super::new_document_tests::choose(&mut app, "  Find...");
    app.execute_queued_commands(&rectangles);
    pump(&mut app);
    assert!(app.ui_tree.top_popup().is_some());
    caption(&app, "Type to search");
}

#[test]
fn search_requests_release_closed_owners_report_closed_documents_and_roll_back_failed_callbacks() {
    let (mut app, view, doc, _) = with_tabs(vec![]);
    edit(&mut app, "find find");
    pump(&mut app);
    app.plugins_system
        .execute_test_script(&format!(
            r#"
        calls=0
        owner=editor.create_text('Search owner',{{region='bottom'}})
        function request()
            editor.documents.find(owner,{doc},'find',true,function(result,error)
                assert(not error and #result.matches==2)
                assert(result.matches[1].start==0 and result.matches[2]['end']==9)
                calls=calls+1
            end)
        end
        request()
    "#
        ))
        .unwrap();
    pump(&mut app);
    app.plugins_system
        .execute_test_script("assert(calls==1); request(); editor.remove(owner)")
        .unwrap();
    pump(&mut app);
    app.plugins_system
        .execute_test_script(
            "assert(calls==1); owner=editor.create_text('Other owner',{region='bottom'})",
        )
        .unwrap();
    pump(&mut app);
    let before = selection(&mut app);
    let version = app.workspace.document(doc).unwrap().version();
    app.plugins_system.execute_test_script(&format!(r#"
        editor.documents.find(owner,{doc},'find',true,function(result)
            editor.set_selection({{owner=owner,view={view},document_id={doc},version=result.version,anchor=0,head=4}})
            error('failed search callback')
        end)
        editor.register_command('test.failed_search',function()
            request()
            editor.set_selection({{owner=owner,view={view},document_id={doc},version={version},anchor=0,head=4}})
            error('failed command')
        end)
    "#,view=view.0)).unwrap();
    pump(&mut app);
    assert_eq!(selection(&mut app), before);
    run(&mut app, "test.failed_search");
    assert_eq!(selection(&mut app), before);
    app.plugins_system
        .execute_test_script("assert(calls==1)")
        .unwrap();
    app.workspace.close_document(doc);
    app.sync_ui_controls();
    app.plugins_system
        .execute_test_script(&format!(
            r#"
        editor.documents.find(owner,{doc},'find',true,function(result,error)
            assert(result==nil and error=='Document is closed')
            missing=true
        end)
    "#
        ))
        .unwrap();
    pump(&mut app);
    app.plugins_system
        .execute_test_script("assert(missing)")
        .unwrap();
}

#[test]
fn find_works_in_read_only_generated_editors() {
    let mut app = App::with_source(
        r#"
        control=editor.create_generated_editor({region='center',width='fill',height='fill'})
        control:set_text('readonly target')
        editor.on_editor_state(control.view,function(state) current=state end)
    "#,
    )
    .unwrap();
    pump(&mut app);
    app.plugins_system
        .execute_test_script("assert(current.read_only); editor.find_dialog(current)")
        .unwrap();
    pump(&mut app);
    let doc = app
        .editor_controls
        .active_state(&app.workspace)
        .unwrap()
        .document_id;
    let version = app.workspace.document(doc).unwrap().version();
    let mut router = PopupInput::default();
    query(&mut app, &mut router, "target");
    assert_eq!(selection(&mut app), (9, 15));
    assert_eq!(app.workspace.document(doc).unwrap().version(), version);
    assert_eq!(
        app.workspace.document(doc).unwrap().text().join("\n"),
        "readonly target"
    );
}
