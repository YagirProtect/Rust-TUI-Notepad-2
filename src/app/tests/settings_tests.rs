use super::{
    new_document_tests::pump,
    support::NoGraphicalDialog,
    tab_overflow_tests::{button, caption, click, frame, run},
};
use crate::tui::popups::PopupInput;
use crate::{
    app::App,
    configuration::tests::support::TestConfiguration,
    contracts::{UiContent, UiNodeId, UiParent},
    plugins_system::PluginsSystem,
};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

fn setup(fixture: &TestConfiguration) -> App {
    let plugins = PluginsSystem::from_source_with_configuration(
        include_str!("../../../plugins/default/plugin.lua"),
        fixture.store.clone(),
        fixture.preferences.clone(),
        fixture.catalog.clone(),
    )
    .unwrap();
    App::with_plugins(plugins, Box::new(NoGraphicalDialog)).unwrap()
}

fn editors(app: &App) -> Vec<UiNodeId> {
    app.ui_tree
        .nodes()
        .filter_map(|node| matches!(node.content, UiContent::Editor { .. }).then_some(node.id))
        .collect()
}

fn page_button(app: &App, title: &str) -> UiNodeId {
    let root = app.ui_tree.top_popup().unwrap();
    let text = app
        .ui_tree
        .nodes()
        .find(|node| {
            app.ui_tree.is_descendant(node.id, root)
                && matches!(&node.content,UiContent::Text {text,..} if text==title)
        })
        .unwrap();
    let Some(UiParent::Node(button)) = app.ui_tree.parent(text.id) else {
        panic!()
    };
    button
}

#[test]
fn settings_pages_switch_and_checkbox_updates_existing_new_and_reloaded_editors() {
    let fixture = TestConfiguration::new();
    let mut app = setup(&fixture);
    run(&mut app, "file.new");
    let before = editors(&app);
    run(&mut app, "app.settings");
    let rects = frame(&mut app, 100, 30);
    let checkbox = caption(&app, "[ ] Show line numbers");
    assert!(rects.contains_key(&checkbox));
    assert!(!rects.contains_key(&caption(&app, "No plugins found.")));
    let plugins = page_button(&app, "  Plugins");
    click(&mut app, plugins, 100, 30);
    let rects = frame(&mut app, 100, 30);
    assert!(!rects.contains_key(&checkbox));
    assert!(rects.contains_key(&caption(&app, "No plugins found.")));
    let editor = page_button(&app, "  Editor");
    click(&mut app, editor, 100, 30);
    let check = button(&app, "[ ] Show line numbers");
    click(&mut app, check, 100, 30);
    caption(&app, "[x] Show line numbers");
    assert!(fixture.store.borrow().settings().editor.line_numbers);
    for id in &before {
        assert!(app.ui_tree.editor_line_numbers(*id));
    }
    let close = page_button(&app, "Close");
    click(&mut app, close, 100, 30);
    assert!(app.ui_tree.top_popup().is_none());
    run(&mut app, "file.new");
    assert_eq!(editors(&app).len(), 3);
    for id in editors(&app) {
        assert!(app.ui_tree.editor_line_numbers(id));
    }
    let loaded = crate::configuration::Configuration::load(fixture.file_system.clone());
    assert!(loaded.settings().editor.line_numbers);
    let plugins = PluginsSystem::from_source_with_configuration(
        include_str!("../../../plugins/default/plugin.lua"),
        std::rc::Rc::new(std::cell::RefCell::new(loaded)),
        fixture.preferences.clone(),
        fixture.catalog.clone(),
    )
    .unwrap();
    let reloaded = App::with_plugins(plugins, Box::new(NoGraphicalDialog)).unwrap();
    for id in editors(&reloaded) {
        assert!(reloaded.ui_tree.editor_line_numbers(id));
    }
    run(&mut app, "app.settings");
    let check = button(&app, "[x] Show line numbers");
    click(&mut app, check, 100, 30);
    assert!(!fixture.store.borrow().settings().editor.line_numbers);
    assert!(
        editors(&app)
            .into_iter()
            .all(|id| !app.ui_tree.editor_line_numbers(id))
    );
}

#[test]
fn settings_are_modal_and_escape_allows_reopening_the_window() {
    let fixture = TestConfiguration::new();
    let mut app = setup(&fixture);
    run(&mut app, "app.settings");
    let root = app.ui_tree.top_popup().unwrap();
    run(&mut app, "app.settings");
    assert_eq!(app.ui_tree.top_popup(), Some(root));
    let rects = frame(&mut app, 100, 30);
    let result = PopupInput::default().handle_event(
        &Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        &mut app.ui_tree,
        &rects,
    );
    assert!(result.closed && result.consumed);
    app.plugins_system.handle_ui_event(&result.action.unwrap());
    pump(&mut app);
    run(&mut app, "app.settings");
    assert_ne!(app.ui_tree.top_popup(), Some(root));
    assert!(app.ui_tree.top_popup().is_some());
}

#[test]
fn failed_config_write_does_not_toggle_the_checkbox_or_editor_option() {
    let fixture = TestConfiguration::new();
    let mut app = setup(&fixture);
    let path = fixture.file_system.config_path();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    run(&mut app, "app.settings");
    let check = button(&app, "[ ] Show line numbers");
    click(&mut app, check, 100, 30);
    caption(&app, "Error");
    caption(&app, "[ ] Show line numbers");
    assert!(!fixture.store.borrow().settings().editor.line_numbers);
    assert!(
        editors(&app)
            .into_iter()
            .all(|id| !app.ui_tree.editor_line_numbers(id))
    );
}
