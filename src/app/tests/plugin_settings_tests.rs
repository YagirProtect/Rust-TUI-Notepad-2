use super::{
    new_document_tests::{choose, input},
    support::NoGraphicalDialog,
    tab_overflow_tests::{button, caption, click, frame, run},
};
use crate::{
    app::App,
    configuration::tests::support::TestConfiguration,
    contracts::{UiContent, UiNodeId, UiParent},
    plugin_preferences::PreferenceValue,
    plugins_system::{PluginCatalog, PluginsSystem},
};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

fn setup(count: usize, long_description: bool) -> (TestConfiguration, App) {
    let fixture = TestConfiguration::new();
    let mut init = Vec::new();
    for index in 0..count {
        let folder = format!("plugin{index:02}");
        let path = fixture.file_system.plugins_path().join(&folder);
        std::fs::create_dir(&path).unwrap();
        let description = if long_description && index == 0 {
            "界".repeat(300)
        } else {
            format!("Description for plugin {index}")
        };
        std::fs::write(path.join("data.json"),serde_json::json!({"name":format!("Plugin {index:02}"),"version":"1.0","description":description,
            "settings":{"enabled":false,"format":"default","count":10}}).to_string()).unwrap();
        std::fs::write(
            path.join("plugin.lua"),
            "error('Changes must not execute this script live')",
        )
        .unwrap();
        init.push(serde_json::json!({"folder":folder,"enabled":index==1}));
    }
    std::fs::write(
        fixture.file_system.plugins_path().join("init.json"),
        serde_json::json!({"plugins":init}).to_string(),
    )
    .unwrap();
    *fixture.catalog.borrow_mut() = PluginCatalog::load(fixture.file_system.clone()).unwrap();
    let plugins = PluginsSystem::from_source_with_configuration(
        include_str!("../../../plugins/default/plugin.lua"),
        fixture.store.clone(),
        fixture.preferences.clone(),
        fixture.catalog.clone(),
    )
    .unwrap();
    let app = App::with_plugins(plugins, Box::new(NoGraphicalDialog)).unwrap();
    (fixture, app)
}

fn open_plugins(app: &mut App) {
    run(app, "app.settings");
    let page = button(app, "  Plugins");
    click(app, page, 100, 30);
}

fn settings_button(app: &App, name: &str) -> UiNodeId {
    let text = app
        .ui_tree
        .nodes()
        .find(|node| {
            matches!(&node.content, UiContent::Text {text,..}
        if text==&format!("[ ] {name}") || text==&format!("[x] {name}"))
        })
        .unwrap();
    let Some(UiParent::Node(title)) = app.ui_tree.parent(text.id) else {
        panic!()
    };
    let mut ancestor = title;
    loop {
        let Some(UiParent::Node(parent)) = app.ui_tree.parent(ancestor) else {
            panic!("Plugin settings button was not found")
        };
        if let Some(label) = app.ui_tree.nodes().find(|node| {
            app.ui_tree.is_descendant(node.id, parent)
                && matches!(&node.content, UiContent::Text {text,..} if text=="Settings")
        }) {
            let Some(UiParent::Node(button)) = app.ui_tree.parent(label.id) else {
                panic!()
            };
            return button;
        }
        ancestor = parent;
    }
}

fn setting_button(app: &App, key: &str, action: &str) -> UiNodeId {
    let heading = caption(app, key);
    let Some(UiParent::Node(rows)) = app.ui_tree.parent(heading) else {
        panic!()
    };
    let children = app.ui_tree.children(rows).unwrap();
    let index = children.iter().position(|id| *id == heading).unwrap();
    let row = children[index + 1];
    let text = app
        .ui_tree
        .nodes()
        .find(|node| {
            app.ui_tree.is_descendant(node.id, row)
                && matches!(&node.content,UiContent::Text {text,..} if text==action)
        })
        .unwrap();
    let Some(UiParent::Node(button)) = app.ui_tree.parent(text.id) else {
        panic!()
    };
    button
}

#[test]
fn plugin_list_shows_enabled_disabled_names_and_limits_unicode_descriptions_to_255() {
    let (fixture, mut app) = setup(3, true);
    open_plugins(&mut app);
    let rects = frame(&mut app, 100, 30);
    let description = caption(&app, &"界".repeat(255));
    assert!(rects.contains_key(&description));
    let checkbox = button(&app, "[ ] Plugin 00");
    click(&mut app, checkbox, 100, 30);
    caption(&app, "[x] Plugin 00");
    assert!(fixture.catalog.borrow().plugins()[0].enabled);
    assert!(!fixture.catalog.borrow().plugins()[0].loaded);
    let saved: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(fixture.file_system.plugins_path().join("init.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(saved["plugins"][0]["enabled"], true);
    assert_eq!(app.workspace.documents().count(), 1);
    let visible_before: Vec<_> = app
        .ui_tree
        .nodes()
        .filter_map(|node| match &node.content {
            UiContent::Text { text, .. } if rects.contains_key(&node.id) => Some(text.clone()),
            _ => None,
        })
        .collect();
    let next = button(&app, "Next >");
    click(&mut app, next, 100, 30);
    let rects = frame(&mut app, 100, 30);
    let visible_after: Vec<_> = app
        .ui_tree
        .nodes()
        .filter_map(|node| match &node.content {
            UiContent::Text { text, .. } if rects.contains_key(&node.id) => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(
        visible_before
            .iter()
            .chain(&visible_after)
            .any(|text| text == "[x] Plugin 01")
    );
    assert!(rects.contains_key(&caption(&app, "[ ] Plugin 02")));
}

#[test]
fn settings_button_shows_only_saved_differences_and_reset_is_scoped_to_the_plugin() {
    let (fixture, mut app) = setup(2, false);
    {
        let mut prefs = fixture.preferences.borrow_mut();
        prefs
            .set("plugin00.enabled".into(), PreferenceValue::Bool(false))
            .unwrap();
        prefs
            .set(
                "plugin00.format".into(),
                PreferenceValue::Text("custom".into()),
            )
            .unwrap();
        prefs
            .set(
                "plugin01.format".into(),
                PreferenceValue::Text("other plugin".into()),
            )
            .unwrap();
    }
    open_plugins(&mut app);
    let settings = settings_button(&app, "Plugin 00");
    click(&mut app, settings, 100, 30);
    caption(&app, "Plugin 00 — Settings");
    caption(&app, "custom");
    caption(&app, "Default: default");
    assert!(
        !app.ui_tree
            .nodes()
            .any(|node| matches!(&node.content,UiContent::Text {text,..} if text=="enabled"))
    );
    let reset = setting_button(&app, "format", "Reset");
    click(&mut app, reset, 100, 30);
    caption(&app, "No modified settings.");
    assert!(
        fixture
            .preferences
            .borrow()
            .get("plugin00.format")
            .is_none()
    );
    assert_eq!(
        fixture.preferences.borrow().get("plugin01.format"),
        Some(&PreferenceValue::Text("other plugin".into()))
    );
}

#[test]
fn editing_boolean_and_numeric_overrides_back_to_defaults_removes_them_from_the_file() {
    let (fixture, mut app) = setup(1, false);
    {
        let mut prefs = fixture.preferences.borrow_mut();
        prefs
            .set("plugin00.enabled".into(), PreferenceValue::Bool(true))
            .unwrap();
        prefs
            .set("plugin00.count".into(), PreferenceValue::Integer(20))
            .unwrap();
    }
    open_plugins(&mut app);
    let settings = settings_button(&app, "Plugin 00");
    click(&mut app, settings, 100, 30);
    let boolean = button(&app, "[x] Enabled");
    click(&mut app, boolean, 100, 30);
    assert!(
        fixture
            .preferences
            .borrow()
            .get("plugin00.enabled")
            .is_none()
    );
    let edit = setting_button(&app, "count", "Edit");
    click(&mut app, edit, 100, 30);
    for _ in 0..2 {
        input(
            &mut app,
            Event::Key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE)),
        );
    }
    input(&mut app, Event::Paste("10".into()));
    choose(&mut app, "Save");
    assert!(fixture.preferences.borrow().get("plugin00.count").is_none());
    caption(&app, "No modified settings.");
    let stored: std::collections::BTreeMap<String, PreferenceValue> = serde_json::from_str(
        &std::fs::read_to_string(fixture.file_system.plugin_prefs_path()).unwrap(),
    )
    .unwrap();
    assert!(stored.is_empty());
}

#[test]
fn empty_string_override_can_be_saved_and_settings_of_disabled_plugins_are_available() {
    let (fixture, mut app) = setup(1, false);
    fixture
        .preferences
        .borrow_mut()
        .set(
            "plugin00.format".into(),
            PreferenceValue::Text("custom".into()),
        )
        .unwrap();
    open_plugins(&mut app);
    let settings = settings_button(&app, "Plugin 00");
    click(&mut app, settings, 100, 30);
    let edit = setting_button(&app, "format", "Edit");
    click(&mut app, edit, 100, 30);
    for _ in 0..6 {
        input(
            &mut app,
            Event::Key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE)),
        );
    }
    choose(&mut app, "Save");
    assert_eq!(
        fixture.preferences.borrow().get("plugin00.format"),
        Some(&PreferenceValue::Text(String::new()))
    );
    assert!(!fixture.catalog.borrow().plugins()[0].loaded);
}

#[test]
fn failed_activation_save_keeps_the_checkbox_and_current_plugin_state() {
    let (fixture, mut app) = setup(1, false);
    let path = fixture.file_system.plugins_path().join("init.json");
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    run(&mut app, "app.plugins");
    frame(&mut app, 100, 30);
    let checkbox = button(&app, "[ ] Plugin 00");
    click(&mut app, checkbox, 100, 30);
    caption(&app, "Error");
    caption(&app, "[ ] Plugin 00");
    assert!(!fixture.catalog.borrow().plugins()[0].enabled);
}

fn move_button(app: &App, name: &str, arrow: &str) -> UiNodeId {
    let settings = settings_button(app, name);
    let Some(UiParent::Node(row)) = app.ui_tree.parent(settings) else {
        panic!()
    };
    let text = app
        .ui_tree
        .nodes()
        .find(|node| {
            app.ui_tree.is_descendant(node.id, row)
                && matches!(&node.content, UiContent::Text {text,..} if text==arrow)
        })
        .unwrap();
    let Some(UiParent::Node(button)) = app.ui_tree.parent(text.id) else {
        panic!()
    };
    button
}

#[test]
fn ui_arrows_move_plugins_in_both_directions_without_changing_activation() {
    let (fixture, mut app) = setup(3, false);
    open_plugins(&mut app);
    let down = move_button(&app, "Plugin 00", "↓");
    let settings = settings_button(&app, "Plugin 00");
    let rects = frame(&mut app, 100, 30);
    assert_eq!(rects[&down].y, rects[&settings].y + 1);
    assert!(rects[&caption(&app, "Description for plugin 0")].right() <= rects[&settings].x);
    click(&mut app, down, 100, 30);
    let catalog = fixture.catalog.borrow();
    assert_eq!(
        catalog
            .plugins()
            .iter()
            .map(|plugin| plugin.folder.as_str())
            .collect::<Vec<_>>(),
        ["plugin01", "plugin00", "plugin02"]
    );
    assert!(catalog.plugins()[0].enabled);
    // This fixture reads metadata without executing the listed plugin scripts.
    assert!(!catalog.plugins()[0].loaded);
    assert!(!catalog.plugins()[1].enabled && !catalog.plugins()[1].loaded);
    drop(catalog);
    let rects = frame(&mut app, 100, 30);
    assert!(rects[&caption(&app, "[x] Plugin 01")].y < rects[&caption(&app, "[ ] Plugin 00")].y);
    let up = move_button(&app, "Plugin 00", "↑");
    click(&mut app, up, 100, 30);
    assert_eq!(fixture.catalog.borrow().plugins()[0].folder, "plugin00");
    let saved: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(fixture.file_system.plugins_path().join("init.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(saved["plugins"][0]["folder"], "plugin00");
    assert_eq!(saved["plugins"][1]["enabled"], true);
    assert_eq!(app.workspace.documents().count(), 1);
}

#[test]
fn moving_the_first_plugin_of_a_page_up_reveals_it_on_the_previous_page() {
    let (fixture, mut app) = setup(8, true);
    open_plugins(&mut app);
    let next = button(&app, "Next >");
    click(&mut app, next, 100, 30);
    let rects = frame(&mut app, 100, 30);
    let title = app
        .ui_tree
        .nodes()
        .filter_map(|node| match &node.content {
            UiContent::Text { text, .. }
                if text.starts_with("[ ] Plugin") || text.starts_with("[x] Plugin") =>
            {
                rects
                    .get(&node.id)
                    .map(|rect| (rect.y, text[4..].to_owned()))
            }
            _ => None,
        })
        .min_by_key(|(y, _)| *y)
        .unwrap()
        .1;
    let folder = title.to_lowercase().replace(' ', "");
    let before = fixture
        .catalog
        .borrow()
        .plugins()
        .iter()
        .position(|plugin| plugin.folder == folder)
        .unwrap();
    assert!(before > 0);
    let up = move_button(&app, &title, "↑");
    click(&mut app, up, 100, 30);
    let after = fixture
        .catalog
        .borrow()
        .plugins()
        .iter()
        .position(|plugin| plugin.folder == folder)
        .unwrap();
    assert_eq!(after, before - 1);
    let rects = frame(&mut app, 100, 30);
    let text = app
        .ui_tree
        .nodes()
        .find(|node| {
            matches!(&node.content, UiContent::Text {text,..}
        if text==&format!("[ ] {title}") || text==&format!("[x] {title}"))
        })
        .unwrap();
    assert!(rects.contains_key(&text.id));
}

#[test]
fn failed_order_write_shows_an_error_and_preserves_the_ui_order() {
    let (fixture, mut app) = setup(2, false);
    open_plugins(&mut app);
    let path = fixture.file_system.plugins_path().join("init.json");
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    let down = move_button(&app, "Plugin 00", "↓");
    click(&mut app, down, 100, 30);
    caption(&app, "Error");
    assert_eq!(fixture.catalog.borrow().plugins()[0].folder, "plugin00");
    assert_eq!(fixture.catalog.borrow().plugins()[1].folder, "plugin01");
    caption(&app, "[ ] Plugin 00");
    caption(&app, "[x] Plugin 01");
}
