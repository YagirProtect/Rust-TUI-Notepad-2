use super::{
    new_document_tests::{edit, pump, temporary, with_tabs},
    tab_overflow_tests::{button, caption, click, frame, run},
};
use crate::{
    app::App,
    contracts::{UiContent, UiNodeId, UiRegion},
    platform::FileDialogChoice,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, layout::Rect};

fn key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    let rectangles = frame(app, 100, 30);
    app.editor_controls.handle_key(
        KeyEvent::new(code, modifiers),
        &mut app.workspace,
        &rectangles,
    );
    pump(app);
}

fn text(app: &App, value: &str) -> UiNodeId {
    caption(app, &format!(" {value} "))
}

#[test]
fn status_bar_docks_below_editor_and_reports_unicode_cursor_and_selection() {
    let (mut app, view, _, _) = with_tabs(vec![]);
    pump(&mut app);
    let rectangles = frame(&mut app, 100, 30);
    let bar = app.ui_tree.roots(UiRegion::Bottom).next().unwrap();
    assert_eq!(rectangles[&bar], Rect::new(0, 29, 100, 1));
    assert_eq!(rectangles[&view], Rect::new(0, 2, 100, 27));
    text(&app, "Untitled | 1 lines, 0 chars");
    text(&app, "Ln 1, Col 1");

    edit(&mut app, "я🦀\nx");
    pump(&mut app);
    text(&app, "Untitled * | 2 lines, 4 chars");
    text(&app, "Ln 2, Col 2");
    key(&mut app, KeyCode::Left, KeyModifiers::SHIFT);
    text(&app, "Ln 2, Col 1 | Sel 1");
    key(&mut app, KeyCode::Left, KeyModifiers::SHIFT);
    text(&app, "Ln 1, Col 3 | Sel 2");
    run(&mut app, "editor.select_all");
    text(&app, "Ln 2, Col 2 | Sel 4");
    key(&mut app, KeyCode::Right, KeyModifiers::NONE);
    text(&app, "Ln 2, Col 2");

    let rectangles = frame(&mut app, 100, 30);
    let editors = app
        .editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rectangles, true);
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal
        .draw(|frame| {
            app.renderer.render_with_controls(
                frame,
                &app.ui_tree,
                &rectangles,
                Default::default(),
                &editors,
                &Default::default(),
            )
        })
        .unwrap();
    let row: String = (0..100)
        .map(|x| terminal.backend().buffer()[(x, 29)].symbol())
        .collect();
    assert!(row.contains("Untitled * | 2 lines, 4 chars"));
    assert!(row.contains("Ln 2, Col 2"));
    assert!(!app.update_lua_ui(std::time::Instant::now()));
}

#[test]
fn status_bar_tracks_save_save_as_undo_and_active_tabs() {
    let first = temporary("status-first.txt");
    let second = temporary("status-renamed.txt");
    let (mut app, _, _, _) = with_tabs(vec![
        FileDialogChoice::Selected(first.clone()),
        FileDialogChoice::Selected(second.clone()),
    ]);
    edit(&mut app, "Saved");
    run(&mut app, "file.save");
    let name = first.file_name().unwrap().to_str().unwrap();
    text(&app, &format!("{name} | 1 lines, 5 chars"));
    run(&mut app, "file.save_as");
    let name = second.file_name().unwrap().to_str().unwrap();
    text(&app, &format!("{name} | 1 lines, 5 chars"));
    edit(&mut app, "!");
    pump(&mut app);
    text(&app, &format!("{name} * | 1 lines, 6 chars"));
    run(&mut app, "editor.undo");
    text(&app, &format!("{name} | 1 lines, 5 chars"));
    run(&mut app, "file.new");
    text(&app, "Untitled | 1 lines, 0 chars");
    text(&app, "Ln 1, Col 1");
    run(&mut app, "tabs.previous");
    text(&app, &format!("{name} | 1 lines, 5 chars"));
    text(&app, "Ln 1, Col 6");
    std::fs::remove_file(first).unwrap();
    std::fs::remove_file(second).unwrap();
}

#[test]
fn plugins_can_add_update_style_click_and_remove_status_buttons_without_losing_editor_focus() {
    let (mut app, view, _, _) = with_tabs(vec![]);
    app.plugins_system
        .execute_test_script(
            r#"
        local bar = editor.plugins.require('default').status_bar
        plugin_item = bar:add_button({text='Plugin'}, function(item)
            item:set_text('Clicked')
            item:set_style({foreground={r=12,g=34,b=56}})
        end)
    "#,
        )
        .unwrap();
    pump(&mut app);
    let id = button(&app, " Plugin ");
    let rectangles = frame(&mut app, 100, 30);
    assert_eq!(rectangles[&id], Rect::new(92, 29, 8, 1));
    click(&mut app, id, 100, 30);
    let rectangles = frame(&mut app, 100, 30);
    assert_eq!(rectangles[&id].width, 9);
    assert_eq!(button(&app, " Clicked "), id);
    assert_eq!(
        app.editor_controls
            .active_state(&app.workspace)
            .unwrap()
            .view,
        view
    );
    edit(&mut app, "After click");
    pump(&mut app);
    text(&app, "Ln 1, Col 12");
    app.plugins_system.execute_test_script("assert(plugin_item:remove()); assert(not plugin_item:remove()); plugin_item:set_text('Removed')").unwrap();
    pump(&mut app);
    assert!(app.ui_tree.node(id).is_none());
    assert!(!app.update_lua_ui(std::time::Instant::now()));
}

#[test]
fn custom_tabs_show_generated_editor_state_or_no_document_without_stale_cursor() {
    let (mut app, _, _, _) = with_tabs(vec![]);
    app.plugins_system
        .execute_test_script(
            r#"
        local host = editor.plugins.require('default')
        generated_tab = host.create_tab({title='Output'}, function()
            output = editor.create_generated_editor({width='fill',height='fill'})
        end)
        output:set_text('Frame\n🦀')
    "#,
        )
        .unwrap();
    pump(&mut app);
    text(&app, "Generated | 2 lines, 7 chars | Read-only");
    text(&app, "Ln 1, Col 1");
    app.plugins_system
        .execute_test_script(
            r#"
        empty_tab = editor.plugins.require('default').create_tab({title='Empty'}, function()
            editor.create_text('No editor here')
        end)
    "#,
        )
        .unwrap();
    pump(&mut app);
    text(&app, "No document");
    app.plugins_system
        .execute_test_script("empty_tab:close(); generated_tab:close()")
        .unwrap();
    pump(&mut app);
    text(&app, "Untitled | 1 lines, 0 chars");
    text(&app, "Ln 1, Col 1");
}

#[test]
fn state_subscriptions_deliver_initial_nil_deduplicate_and_end_with_owner() {
    let mut app = App::with_source(
        r#"
        calls, second_calls = 0, 0
        owner = editor.create_text('Owner')
        other = editor.create_text('Other')
        editor.on_editor_state(owner, function(state) calls = calls + 1; last = state end)
        editor.on_editor_state(other, function() second_calls = second_calls + 1 end)
    "#,
    )
    .unwrap();
    pump(&mut app);
    app.plugins_system.execute_test_script("assert(calls == 1 and second_calls == 1 and last == nil); view = editor.create_editor({region='center',width='fill',height='fill'})").unwrap();
    pump(&mut app);
    app.plugins_system.execute_test_script("assert(calls == 2 and last.view == view and last.line == 1 and last.column == 1); editor.on_editor_state(owner, nil)").unwrap();
    edit(&mut app, "abc");
    pump(&mut app);
    app.plugins_system
        .execute_test_script("assert(calls == 2 and second_calls == 3); editor.remove(other)")
        .unwrap();
    pump(&mut app);
    edit(&mut app, "!");
    pump(&mut app);
    app.plugins_system
        .execute_test_script("assert(calls == 2 and second_calls == 3)")
        .unwrap();
}

#[test]
fn failed_container_does_not_leave_an_editor_state_subscription() {
    let mut app = App::with_source(
        r#"
        calls = 0
        assert(not pcall(function()
            editor.row({region='bottom'}, function(owner)
                editor.on_editor_state(owner, function() calls = calls + 1 end)
                error('Rollback')
            end)
        end))
        editor.status_bar({parent=editor.column({region='center'}, function() end)})
    "#,
    )
    .unwrap();
    pump(&mut app);
    app.plugins_system
        .execute_test_script("assert(calls == 0)")
        .unwrap();
    assert!(
        app.ui_tree
            .nodes()
            .all(|node| !matches!(node.content, UiContent::Editor { .. }))
    );
}
