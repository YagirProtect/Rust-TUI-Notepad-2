use super::{
    new_document_tests::{edit, pump},
    tab_overflow_tests::{button, caption, click, frame, run},
};
use crate::{
    app::App,
    contracts::{UiContent, UiNodeId, UiParent},
    tui::{c_ui_interaction_state::UiInteractionState, c_ui_renderer::UiRenderer},
};
use ratatui::{Terminal, backend::TestBackend};
use std::time::{Duration, Instant};

const DEFAULT: &str = include_str!("../../../plugins/default/plugin.lua");
const PLUGIN: &str = include_str!("../../../examples/plugins/bad_apple/plugin.lua");
const FIXTURE: &str = include_str!("bad_apple_fixture.lua");

fn source(options: &str) -> String {
    format!("frame_count=10\n{options}\n{FIXTURE}\n{DEFAULT}\n{PLUGIN}")
}
fn setup(options: &str) -> App {
    let mut app = App::with_source(&source(options)).unwrap();
    pump(&mut app);
    app
}
fn generated(app: &App) -> (UiNodeId, u64) {
    let document = app
        .workspace
        .documents()
        .find(|doc| doc.is_generated())
        .unwrap();
    let doc_id = document.id();
    let view = app
        .ui_tree
        .nodes()
        .find(
            |node| matches!(node.content, UiContent::Editor { document_id:Some(id) } if id==doc_id),
        )
        .unwrap()
        .id;
    (view, doc_id)
}
fn advance(app: &mut App, milliseconds: u64) {
    app.plugins_system
        .execute_test_script(&format!("playback_ms={milliseconds}"))
        .unwrap();
    app.update_lua_ui(Instant::now() + Duration::from_secs(1));
    pump(app);
}

#[test]
fn bad_apple_uses_a_real_generated_editor_inside_a_default_plugin_tab() {
    let mut app = setup("");
    let (view, doc_id) = generated(&app);
    let document = app.workspace.document(doc_id).unwrap();
    assert_eq!(document.text().len(), 36);
    assert!(document.text().iter().all(|line| line == &"A".repeat(96)));
    assert_eq!(app.workspace.documents().count(), 2);
    caption(&app, " Bad Apple ");
    assert!(frame(&mut app, 100, 40).contains_key(&view));
    advance(&mut app, 100);
    let document = app.workspace.document(doc_id).unwrap();
    assert_eq!(document.text().len(), 36);
    assert!(document.text().iter().all(|line| line == &"D".repeat(96)));
    app.plugins_system
        .execute_test_script("assert(video_reads==2 and media_launches==0 and not video_closed)")
        .unwrap();
    assert!(
        !app.document_files
            .view_state(view, &app.workspace, &app.ui_tree)
            .unwrap()
            .dirty
    );
}

#[test]
fn switching_tabs_keeps_animation_bound_to_its_own_buffer_and_protects_user_text() {
    let mut app = setup("");
    let (_, generated_doc) = generated(&app);
    run(&mut app, "file.new");
    edit(&mut app, "User text");
    let user_doc = app
        .workspace
        .documents()
        .find(|doc| !doc.is_generated() && doc.char_count() > 0)
        .unwrap()
        .id();
    advance(&mut app, 100);
    assert_eq!(
        app.workspace.document(user_doc).unwrap().text().join("\n"),
        "User text"
    );
    assert!(app.workspace.document(generated_doc).unwrap().text()[0].starts_with('D'));
    let requests = app
        .document_files
        .view_state(generated(&app).0, &app.workspace, &app.ui_tree)
        .unwrap();
    assert!(!requests.dirty);
}

#[test]
fn closing_the_tab_stops_playback_and_releases_the_generated_document() {
    let mut app = setup("");
    let (_, doc_id) = generated(&app);
    frame(&mut app, 100, 40);
    let title = button(&app, " Bad Apple ");
    let Some(UiParent::Node(row)) = app.ui_tree.parent(title) else {
        panic!()
    };
    let cross = app.ui_tree.children(row).unwrap()[1];
    click(&mut app, cross, 100, 40);
    assert!(app.ui_tree.top_popup().is_none());
    assert!(app.workspace.document(doc_id).is_none());
    app.plugins_system
        .execute_test_script("assert(video_closed and video_reads==1)")
        .unwrap();
    advance(&mut app, 1000);
    app.plugins_system
        .execute_test_script("assert(video_closed and video_reads==1)")
        .unwrap();
    assert_eq!(
        app.plugins_system
            .poll_timeout(Instant::now(), Duration::from_millis(50)),
        Duration::from_millis(50)
    );
}

#[test]
fn playback_finishes_without_launching_external_media() {
    let mut app = setup("frame_count=2");
    advance(&mut app, 34);
    let (_, id) = generated(&app);
    assert!(app.workspace.document(id).unwrap().text()[0].starts_with('B'));
    advance(&mut app, 1000);
    caption(&app, "Bad Apple — playback finished");
    caption(&app, " Bad Apple — finished ");
    app.plugins_system
        .execute_test_script("assert(video_closed and media_launches==0)")
        .unwrap();
    assert_eq!(
        app.plugins_system
            .poll_timeout(Instant::now(), Duration::from_millis(50)),
        Duration::from_millis(50)
    );
}

#[test]
fn ascii_playback_never_launches_an_external_player() {
    let mut app = setup("");
    let (_, id) = generated(&app);
    assert!(app.workspace.document(id).unwrap().text()[0].starts_with('A'));
    advance(&mut app, 100);
    assert!(app.workspace.document(id).unwrap().text()[0].starts_with('D'));
    app.plugins_system
        .execute_test_script("assert(media_launches==0 and video_reads==2 and not video_closed)")
        .unwrap();
    assert!(!app.ui_tree.nodes().any(|node|matches!(&node.content,UiContent::Text {text,..} if text.contains("MP4 could not be opened"))));
    advance(&mut app, 1000);
    app.plugins_system
        .execute_test_script("assert(media_launches==0 and video_closed)")
        .unwrap();
}

#[test]
fn missing_or_invalid_frames_and_missing_provider_report_the_problem() {
    let app = setup("missing_frames=true");
    caption(&app, "Bad Apple: frames not found.");
    assert!(app.workspace.documents().all(|doc| !doc.is_generated()));
    app.plugins_system
        .execute_test_script("assert(media_launches==0)")
        .unwrap();
    let error = App::with_source(&source("invalid_frames=true"))
        .err()
        .unwrap()
        .to_string();
    assert!(error.contains("invalid frame format"));
    let error = App::with_source(&format!("{FIXTURE}\n{PLUGIN}"))
        .err()
        .unwrap()
        .to_string();
    assert!(error.contains("Plugin API 'default'") && error.contains("plugins/init.json"));
}

#[test]
fn read_errors_close_the_file_and_stop_scheduling_updates() {
    let mut app = setup("fail_read=true");
    assert!(app.ui_tree.nodes().any(
        |node| matches!(&node.content,UiContent::Text {text,..} if text.contains("read failed"))
    ));
    app.plugins_system
        .execute_test_script("assert(video_closed and video_reads==1)")
        .unwrap();
    advance(&mut app, 1000);
    app.plugins_system
        .execute_test_script("assert(video_reads==1)")
        .unwrap();
}

#[test]
fn default_exports_tabs_for_arbitrary_plugin_controls() {
    let mut app = App::with_source(&format!(
        "{DEFAULT}\n{}",
        r#"
        local host=editor.plugins.require('default')
        tools=host.create_tab({title='Tools'},function(tab)
            editor.create_text('Plugin content',{parent=tab.content})
            local button=editor.create_button({height=1},function() end)
            editor.create_text('Plugin button',{parent=button})
        end)
        assert(tools:is_open())
    "#
    ))
    .unwrap();
    let text = caption(&app, "Plugin content");
    assert!(frame(&mut app, 100, 30).contains_key(&text));
    assert_eq!(app.workspace.documents().count(), 1);
    app.plugins_system
        .execute_test_script(
            "tools:set_title('Renamed tools');tools:close();assert(not tools:is_open())",
        )
        .unwrap();
    pump(&mut app);
    assert!(app.ui_tree.node(text).is_none());
    assert_eq!(app.workspace.documents().count(), 1);
}

#[test]
fn animated_buffers_do_not_invalidate_exit_confirmation_for_regular_documents() {
    let mut app = setup("");
    run(&mut app, "file.new");
    edit(&mut app, "Unsaved user document");
    run(&mut app, "app.exit");
    assert!(app.ui_tree.top_popup().is_some());
    advance(&mut app, 100);
    super::new_document_tests::choose(&mut app, "Don't Save");
    assert!(app.exit_requested);
}

#[test]
fn closing_before_the_first_frame_is_applied_discards_the_pending_update() {
    let mut app=App::with_source(&format!("{DEFAULT}\n{}",r#"
        local output
        tab=editor.plugins.require('default').create_tab({title='Pending'},function()
            output=editor.create_generated_editor({})
        end)
        output:set_text('Pending frame',function(ok,error) assert(not ok and error); cancelled=true end)
        tab:close()
    "#)).unwrap();
    pump(&mut app);
    app.plugins_system
        .execute_test_script("assert(cancelled)")
        .unwrap();
    assert_eq!(app.workspace.documents().count(), 1);
    assert!(
        app.workspace
            .documents()
            .all(|doc| !doc.is_generated() && doc.char_count() == 0)
    );
}

#[test]
fn a_failed_lua_callback_does_not_apply_its_queued_generated_update() {
    let mut app = App::with_source(
        r#"
        output=editor.create_generated_editor({region='center'})
        output:set_text('Original')
        editor.register_command('test.fail',function()
            output:set_text('Discarded')
            error('Rollback generated request')
        end)
    "#,
    )
    .unwrap();
    pump(&mut app);
    run(&mut app, "test.fail");
    let (_, doc) = generated(&app);
    assert_eq!(app.workspace.document(doc).unwrap().text(), ["Original"]);
}

#[test]
fn a_writer_rejects_a_view_rebound_to_another_document() {
    use crate::contracts::UiCommand;
    let mut app = App::with_source(
        r#"
        output=editor.create_generated_editor({region='center'})
        output:set_text('Original')
    "#,
    )
    .unwrap();
    pump(&mut app);
    let (view, original) = generated(&app);
    let other = app.workspace.create_generated_document();
    app.workspace
        .document_mut(other)
        .unwrap()
        .replace_generated_text("Keep other buffer")
        .unwrap();
    app.ui_tree
        .apply(UiCommand::SetContent {
            id: view,
            content: UiContent::Editor {
                document_id: Some(other),
            },
        })
        .unwrap();
    app.sync_ui_controls();
    app.plugins_system.execute_test_script("output:set_text('Wrong target',function(ok,error) assert(not ok and error);rejected=true end)").unwrap();
    pump(&mut app);
    app.plugins_system
        .execute_test_script("assert(rejected)")
        .unwrap();
    assert!(app.workspace.document(original).is_none());
    assert_eq!(
        app.workspace.document(other).unwrap().text(),
        ["Keep other buffer"]
    );
}

#[test]
#[ignore = "requires downloaded plugins/bad_apple/frames.txt"]
fn downloaded_frames_render_and_play_to_completion() {
    let source = format!(
        "playback_ms=0;editor.now_ms=function() return playback_ms end\n{DEFAULT}\n{PLUGIN}"
    );
    let mut app = App::with_source(&source).unwrap();
    pump(&mut app);
    advance(&mut app, 5000);
    let (view, _) = generated(&app);
    let rectangles = frame(&mut app, 100, 40);
    let snapshots = app
        .editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rectangles, true);
    let area = rectangles[&view];
    let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
    terminal
        .draw(|frame| {
            UiRenderer::new().render_with_editors(
                frame,
                &app.ui_tree,
                &rectangles,
                UiInteractionState::default(),
                &snapshots,
            )
        })
        .unwrap();
    assert!((area.y..area.bottom()).any(|y| {
        (area.x..area.right()).any(|x| terminal.backend().buffer()[(x, y)].symbol() == "@")
    }));
    advance(&mut app, 220000);
    caption(&app, "Bad Apple — playback finished");
}
