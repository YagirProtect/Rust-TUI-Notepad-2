use super::{
    new_document_tests::{edit, pump},
    support::NoGraphicalDialog,
    tab_overflow_tests::{caption, frame, run},
};
use crate::{
    app::App,
    configuration::tests::support::TestConfiguration,
    contracts::{EditorSnapshot, UiContent, UiNodeId},
    plugins_system::{PluginCatalog, PluginsSystem},
};
use ratatui::{Terminal, backend::TestBackend, style::Color};
use std::time::{Duration, Instant};

pub(super) fn setup(with_syntax: bool) -> (TestConfiguration, App, UiNodeId, u64) {
    let fixture = TestConfiguration::new();
    let folder = fixture.file_system.plugins_path().join("syntax_delimiters");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(
        folder.join("data.json"),
        include_str!("../../../plugins/syntax_delimiters/data.json"),
    )
    .unwrap();
    *fixture.catalog.borrow_mut() = PluginCatalog::load(fixture.file_system.clone()).unwrap();
    let mut source = include_str!("../../../plugins/default/plugin.lua").to_owned();
    if with_syntax {
        source.push_str(include_str!("../../../plugins/syntax/plugin.lua"));
    }
    source.push_str(include_str!(
        "../../../plugins/syntax_delimiters/plugin.lua"
    ));
    let plugins = PluginsSystem::from_source_with_configuration(
        &source,
        fixture.store.clone(),
        fixture.preferences.clone(),
        fixture.catalog.clone(),
    )
    .unwrap();
    let mut app = App::with_plugins(plugins, Box::new(NoGraphicalDialog)).unwrap();
    pump(&mut app);
    let state = app.editor_controls.active_state(&app.workspace).unwrap();
    (fixture, app, state.view, state.document_id)
}
fn snapshot(app: &mut App, view: UiNodeId) -> EditorSnapshot {
    let rectangles = frame(app, 100, 30);
    app.editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rectangles, true)
        .remove(&view)
        .unwrap()
}
fn set_language(app: &mut App, doc: u64, mode: &str) {
    app.plugins_system
        .execute_test_script(&format!(
            "editor.plugins.require('syntax').set_language({doc},'{mode}')"
        ))
        .unwrap();
    app.update_lua_ui(Instant::now() + Duration::from_millis(250));
    pump(app);
}
pub(super) fn rendered_color(app: &mut App, view: UiNodeId, column: u16) -> Color {
    let rectangles = frame(app, 100, 30);
    let area = rectangles[&view];
    let editors = app
        .editor_controls
        .snapshots(&app.ui_tree, &app.workspace, &rectangles, true);
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal
        .draw(|frame| {
            app.renderer.render_with_editors(
                frame,
                &app.ui_tree,
                &rectangles,
                Default::default(),
                &editors,
            )
        })
        .unwrap();
    terminal.backend().buffer()[(area.x + column, area.y)].fg
}

#[test]
fn delimiter_plugin_renders_pairs_independently_without_running_syntax_plugin() {
    let (_fixture, mut app, view, _) = setup(false);
    edit(&mut app, "{()}()");
    pump(&mut app);
    assert_eq!(rendered_color(&mut app, view, 0), Color::Rgb(255, 209, 102));
    assert_eq!(rendered_color(&mut app, view, 3), Color::Rgb(255, 209, 102));
    assert_eq!(rendered_color(&mut app, view, 1), Color::Rgb(98, 217, 255));
    assert_eq!(rendered_color(&mut app, view, 2), Color::Rgb(98, 217, 255));
    assert_eq!(rendered_color(&mut app, view, 4), Color::Rgb(255, 127, 200));
}

#[test]
fn syntax_and_delimiters_share_analysis_and_manual_language_changes_refresh_exclusions() {
    let (_fixture, mut app, view, doc) = setup(true);
    set_language(&mut app, doc, "cs");
    app.plugins_system
        .execute_test_script(
            r#"
        reads,parses=0,0
        local read=editor.documents.read
        editor.documents.read=function(...) reads=reads+1;return read(...) end
        local highlighter=require('syntax.highlighter')
        local highlight=highlighter.highlight
        highlighter.highlight=function(...) parses=parses+1;return highlight(...) end
    "#,
        )
        .unwrap();
    edit(&mut app, "{ \"()\" /* {} */ () }");
    pump(&mut app);
    app.plugins_system
        .execute_test_script("assert(reads==1 and parses==1)")
        .unwrap();
    assert_eq!(rendered_color(&mut app, view, 0), Color::Rgb(255, 209, 102));
    assert_eq!(rendered_color(&mut app, view, 3), Color::Rgb(166, 207, 142));
    assert_eq!(
        rendered_color(&mut app, view, 10),
        Color::Rgb(121, 139, 115)
    );
    let colored = snapshot(&mut app, view).decorations.len();
    set_language(&mut app, doc, "text");
    assert_eq!(rendered_color(&mut app, view, 3), Color::Rgb(98, 217, 255));
    assert_eq!(snapshot(&mut app, view).decorations.len(), 8);
    assert!(colored > 4);
}

#[test]
fn palette_edits_apply_live_and_invalid_values_fall_back_without_changing_document_history() {
    let (fixture, mut app, view, doc) = setup(false);
    edit(&mut app, "{}(){}");
    pump(&mut app);
    let version = app.workspace.document(doc).unwrap().version();
    app.plugins_system
        .execute_test_script(
            "editor.plugins.set_setting('syntax_delimiters','palette','#112233, #445566')",
        )
        .unwrap();
    app.update_lua_ui(Instant::now() + Duration::from_millis(250));
    pump(&mut app);
    assert_eq!(rendered_color(&mut app, view, 0), Color::Rgb(17, 34, 51));
    assert_eq!(rendered_color(&mut app, view, 2), Color::Rgb(68, 85, 102));
    assert_eq!(rendered_color(&mut app, view, 4), Color::Rgb(17, 34, 51));
    assert!(
        fixture
            .preferences
            .borrow()
            .get("syntax_delimiters.palette")
            .is_some()
    );
    app.plugins_system.execute_test_script("editor.plugins.set_setting('syntax_delimiters','palette','invalid'); editor.plugins.require('syntax_delimiters').refresh()").unwrap();
    pump(&mut app);
    caption(&app, " {!} ");
    assert_eq!(rendered_color(&mut app, view, 0), Color::Rgb(255, 209, 102));
    app.plugins_system.execute_test_script("editor.plugins.reset_setting('syntax_delimiters','palette'); editor.plugins.require('syntax_delimiters').refresh()").unwrap();
    pump(&mut app);
    caption(&app, " {} ");
    assert!(
        fixture
            .preferences
            .borrow()
            .get("syntax_delimiters.palette")
            .is_none()
    );
    assert_eq!(app.workspace.document(doc).unwrap().version(), version);
    run(&mut app, "editor.undo");
    assert_eq!(app.workspace.document(doc).unwrap().char_count(), 0);
}

#[test]
fn destroying_delimiter_plugin_removes_only_its_colors_and_preserves_syntax() {
    let (_fixture, mut app, view, doc) = setup(true);
    set_language(&mut app, doc, "cs");
    edit(&mut app, "{ return; }");
    pump(&mut app);
    assert_eq!(rendered_color(&mut app, view, 0), Color::Rgb(255, 209, 102));
    app.plugins_system
        .execute_test_script("editor.plugins.require('syntax_delimiters').destroy()")
        .unwrap();
    pump(&mut app);
    assert_eq!(rendered_color(&mut app, view, 0), Color::Rgb(230, 235, 245));
    assert_eq!(rendered_color(&mut app, view, 2), Color::Rgb(198, 145, 225));
    assert!(
        !app.ui_tree
            .nodes()
            .any(|node| matches!(&node.content,UiContent::Text{text,..} if text==" {} "))
    );
}

#[test]
fn documents_have_independent_color_sequences_and_undo_redo_rebuilds_pairs() {
    let (_fixture, mut app, first, first_doc) = setup(false);
    edit(&mut app, "{}");
    pump(&mut app);
    run(&mut app, "file.new");
    let second = app
        .editor_controls
        .active_state(&app.workspace)
        .unwrap()
        .view;
    edit(&mut app, "(){}");
    pump(&mut app);
    assert_eq!(
        rendered_color(&mut app, second, 0),
        Color::Rgb(255, 209, 102)
    );
    assert_eq!(
        rendered_color(&mut app, second, 2),
        Color::Rgb(98, 217, 255)
    );
    run(&mut app, "editor.undo");
    assert!(snapshot(&mut app, second).decorations.is_empty());
    run(&mut app, "editor.redo");
    assert_eq!(
        rendered_color(&mut app, second, 2),
        Color::Rgb(98, 217, 255)
    );
    run(&mut app, "tabs.previous");
    assert_eq!(
        rendered_color(&mut app, first, 0),
        Color::Rgb(255, 209, 102)
    );
    assert_eq!(app.workspace.document(first_doc).unwrap().text(), &["{}"]);
}
