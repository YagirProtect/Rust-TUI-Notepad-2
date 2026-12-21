use serde_json::json;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::contracts::{UiCommand, UiContent, UiNodeId};
use crate::file_system::c_file_system::FileSystem;
use crate::plugins_system::PluginsSystem;

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

struct TestDirectory {
    path: PathBuf,
    parent: PathBuf,
    fs: FileSystem,
}

impl TestDirectory {
    fn new() -> Self {
        let parent = std::env::temp_dir().canonicalize().unwrap();
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!(
            "notepad2-plugin-tests-{}-{timestamp}-{id}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        let file_system = FileSystem::new(Some(path.clone())).unwrap();
        Self {
            path,
            parent,
            fs: file_system,
        }
    }

    fn plugin(&self, folder: &str, source: &str) {
        let path = self.fs.plugins_path().join(folder);
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join("data.json"),
            json!({
                "name": folder, "version": "1.0.0", "description": "Test plugin",
            })
            .to_string(),
        )
        .unwrap();
        fs::write(path.join("plugin.lua"), source).unwrap();
    }

    fn init(&self, value: serde_json::Value) {
        fs::write(self.fs.plugins_path().join("init.json"), value.to_string()).unwrap();
    }

    fn load(&self) -> std::io::Result<PluginsSystem> {
        let mut staging_tree = crate::tui::ui_tree::c_ui_tree::UiTree::new();
        PluginsSystem::new(
            &self.fs,
            std::rc::Rc::new(crate::application_arguments::ApplicationArguments::default()),
            UiNodeId(10),
            crate::command_system::tests::support::command_system(),
            std::rc::Rc::new(std::cell::RefCell::new(
                crate::configuration::Configuration::load(self.fs.clone()),
            )),
            std::rc::Rc::new(std::cell::RefCell::new(
                crate::plugin_preferences::PluginPreferences::load(self.fs.clone()),
            )),
            |commands| {
                staging_tree
                    .apply_batch(commands)
                    .map_err(|error| std::io::Error::other(format!("Invalid plugin UI: {error:?}")))
            },
        )
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        assert_eq!(self.path.parent(), Some(self.parent.as_path()));
        assert!(
            self.path
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("notepad2-plugin-tests-")
        );
        fs::remove_dir_all(&self.path).unwrap();
    }
}

#[test]
fn configured_order_shares_lua_environment_ids_and_timers() {
    let directory = TestDirectory::new();
    directory.plugin(
        "z_first",
        "shared = editor.create_text('first'); editor.custom = function() return 'second' end",
    );
    directory.plugin("a_second", "assert(shared == 10); local id = editor.create_text(editor.custom()); assert(id == 11); editor.after(100, function() editor.set_text(shared, 'timer') end)");
    directory.init(json!({"plugins": [
        {"folder": "z_first", "enabled": true},
        {"folder": "a_second", "enabled": true},
    ]}));
    let start = Instant::now();
    let mut system = directory.load().unwrap();
    assert!(system.plugins().iter().all(|plugin| plugin.enabled));
    let commands = system.take_commands();
    assert_eq!(commands.len(), 2);
    for (command, expected) in commands.into_iter().zip(["first", "second"]) {
        let UiCommand::Create { node, .. } = command else {
            panic!("expected Create")
        };
        assert!(matches!(node.content, UiContent::Text { text, .. } if text == expected));
    }
    system.tick(start + Duration::from_millis(200));
    assert_eq!(
        system.take_commands(),
        vec![UiCommand::SetContent {
            id: UiNodeId(10),
            content: UiContent::Text {
                text: "timer".to_owned(),
                wrap: false
            },
        }]
    );
}

#[test]
fn reversing_dependencies_reports_the_failing_plugin_path() {
    let directory = TestDirectory::new();
    directory.plugin("first", "shared = true");
    directory.plugin("second", "assert(shared, 'dependency not loaded')");
    directory.init(json!({"plugins": [
        {"folder": "second", "enabled": true}, {"folder": "first", "enabled": true},
    ]}));
    let system = directory.load().unwrap();
    let error = system.plugins()[0].load_error.clone().unwrap();
    assert!(!system.plugins()[0].loaded);
    assert!(system.plugins()[1].loaded);
    assert!(error.contains("second"));
    assert!(error.contains("plugin.lua"));
    assert!(error.contains("dependency not loaded"));
}

#[test]
fn disabled_and_unlisted_plugins_are_not_executed_or_required_to_have_scripts() {
    let directory = TestDirectory::new();
    directory.plugin("disabled", "error('must not run')");
    fs::remove_file(directory.fs.plugins_path().join("disabled/plugin.lua")).unwrap();
    directory.plugin("unlisted", "invalid Lua syntax!!!");
    directory.plugin("enabled", "editor.create_text('active')");
    directory.init(json!({"plugins": [
        {"folder": "disabled", "enabled": false}, {"folder": "enabled", "enabled": true},
    ]}));
    let system = directory.load().unwrap();
    assert_eq!(system.take_commands().len(), 1);
    assert_eq!(system.plugins().len(), 3);
    assert_eq!(
        system
            .plugins()
            .iter()
            .filter(|plugin| plugin.enabled)
            .count(),
        1
    );
    assert_eq!(system.plugins()[0].data.version, "1.0.0");
}

#[test]
fn missing_init_is_created_without_automatically_enabling_plugins() {
    let directory = TestDirectory::new();
    directory.plugin("new_plugin", "error('must not auto-load')");
    fs::write(
        directory.fs.plugins_path().join("loose.lua"),
        "error('ignored')",
    )
    .unwrap();
    let system = directory.load().unwrap();
    assert!(system.take_commands().is_empty());
    assert!(!system.plugins()[0].enabled);
    let config: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(directory.fs.plugins_path().join("init.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(config, json!({"plugins": []}));
}

#[test]
fn duplicate_and_invalid_folder_entries_are_preserved_before_recovery() {
    let directory = TestDirectory::new();
    directory.plugin("known", "");
    for entries in [
        json!([{"folder":"known","enabled":true},{"folder":"known","enabled":false}]),
        json!([{"folder":"missing","enabled":true},{"folder":"missing","enabled":false}]),
        json!([{"folder":"","enabled":true}]),
        json!([{"folder":".","enabled":true}]),
        json!([{"folder":"..","enabled":true}]),
        json!([{"folder":"../known","enabled":true}]),
        json!([{"folder":"..\\known","enabled":true}]),
        json!([{"folder":"/known","enabled":true}]),
        json!([{"folder":"known/subfolder","enabled":true}]),
    ] {
        let source = json!({"plugins": entries}).to_string();
        fs::write(directory.fs.plugins_path().join("init.json"), &source).unwrap();
        let system = directory.load().unwrap();
        assert!(!system.plugins()[0].enabled);
        assert!(system.take_commands().is_empty());
        assert!(
            fs::read_dir(directory.fs.plugins_path())
                .unwrap()
                .any(|entry| {
                    let path = entry.unwrap().path();
                    path.extension().is_some_and(|extension| extension == "bak")
                        && fs::read(path).unwrap() == source.as_bytes()
                })
        );
    }
}

#[test]
fn removed_plugin_folders_are_skipped_without_changing_remaining_order_or_activation() {
    let directory = TestDirectory::new();
    directory.plugin("removed_enabled", "");
    directory.plugin("removed_disabled", "error('must not run')");
    directory.plugin("z_first", "editor.create_text('first')");
    directory.plugin("a_second", "editor.create_text('second')");
    directory.plugin("disabled", "error('must not run')");
    directory.plugin("unlisted", "error('must not auto-enable')");
    directory.init(json!({"plugins": [
        {"folder":"removed_enabled","enabled":true},
        {"folder":"z_first","enabled":true},
        {"folder":"removed_disabled","enabled":false},
        {"folder":"disabled","enabled":false},
        {"folder":"a_second","enabled":true}
    ]}));
    drop(directory.load().unwrap());
    for name in ["removed_enabled", "removed_disabled"] {
        let folder = directory.fs.plugins_path().join(name);
        fs::remove_file(folder.join("plugin.lua")).unwrap();
        fs::remove_file(folder.join("data.json")).unwrap();
        fs::remove_dir(folder).unwrap();
    }
    let path = directory.fs.plugins_path().join("init.json");
    let source = fs::read(&path).unwrap();
    let system = directory.load().unwrap();
    assert_eq!(
        system
            .plugins()
            .iter()
            .map(|plugin| plugin.folder.clone())
            .collect::<Vec<_>>(),
        ["z_first", "disabled", "a_second", "unlisted"]
    );
    assert!(
        system
            .plugins()
            .iter()
            .all(|plugin| plugin.enabled == plugin.loaded)
    );
    assert!(!system.plugins()[1].enabled && !system.plugins()[3].enabled);
    assert!(!system.catalog.borrow().restart_required());
    let texts: Vec<_> = system
        .take_commands()
        .into_iter()
        .filter_map(|command| match command {
            UiCommand::Create { node, .. } => match node.content {
                UiContent::Text { text, .. } => Some(text),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["first", "second"]);
    assert_eq!(fs::read(&path).unwrap(), source);

    // A settings write persists the normalized catalog without resurrecting removed entries.
    system
        .catalog
        .borrow_mut()
        .set_enabled("disabled", true)
        .unwrap();
    let saved: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(
        saved,
        json!({"plugins": [
            {"folder":"z_first","enabled":true},
            {"folder":"disabled","enabled":true},
            {"folder":"a_second","enabled":true}
        ]})
    );
}

#[test]
fn config_with_only_missing_plugins_loads_an_empty_catalog_without_restart_requirement() {
    let directory = TestDirectory::new();
    directory.init(json!({"plugins": [
        {"folder":"removed_enabled","enabled":true},
        {"folder":"removed_disabled","enabled":false}
    ]}));
    let system = directory.load().unwrap();
    assert!(system.plugins().is_empty());
    assert!(system.take_commands().is_empty());
    assert!(!system.catalog.borrow().restart_required());
}

#[test]
fn malformed_config_recovers_and_bad_metadata_is_reported_without_stopping_startup() {
    let directory = TestDirectory::new();
    directory.plugin("example", "");
    for source in [
        "{",
        "{}",
        r#"{"plugins":[{"folder":"example","enabeld":true}]}"#,
    ] {
        fs::write(directory.fs.plugins_path().join("init.json"), source).unwrap();
        let system = directory.load().unwrap();
        assert!(!system.plugins()[0].enabled);
        assert!(
            fs::read_dir(directory.fs.plugins_path())
                .unwrap()
                .any(|entry| {
                    let path = entry.unwrap().path();
                    path.extension().is_some_and(|extension| extension == "bak")
                        && fs::read(path).unwrap() == source.as_bytes()
                })
        );
    }
    directory.init(json!({"plugins": []}));
    for value in [
        json!({"name":"example"}),
        json!({"name":"","version":"1","description":""}),
    ] {
        fs::write(
            directory.fs.plugins_path().join("example/data.json"),
            value.to_string(),
        )
        .unwrap();
        let system = directory.load().unwrap();
        assert!(
            system.plugins()[0]
                .load_error
                .as_ref()
                .unwrap()
                .contains("data.json")
        );
        assert!(!system.plugins()[0].loaded);
    }
}

#[test]
fn missing_enabled_script_and_missing_manifest_report_their_paths() {
    let directory = TestDirectory::new();
    directory.plugin("example", "");
    directory.init(json!({"plugins": [{"folder":"example","enabled":true}]}));
    fs::remove_file(directory.fs.plugins_path().join("example/plugin.lua")).unwrap();
    let system = directory.load().unwrap();
    assert!(
        system.plugins()[0]
            .load_error
            .as_ref()
            .unwrap()
            .contains("plugin.lua")
    );
    assert!(!system.plugins()[0].loaded);
    fs::remove_file(directory.fs.plugins_path().join("example/data.json")).unwrap();
    let system = directory.load().unwrap();
    assert!(
        system.plugins()[0]
            .load_error
            .as_ref()
            .unwrap()
            .contains("data.json")
    );
    assert!(!system.plugins()[0].loaded);
}

#[test]
fn json_and_lua_utf8_bom_are_supported() {
    let directory = TestDirectory::new();
    directory.plugin("bom", "\u{feff}editor.create_text('Привет')");
    let root = directory.fs.plugins_path();
    let data = fs::read_to_string(root.join("bom/data.json")).unwrap();
    fs::write(root.join("bom/data.json"), format!("\u{feff}{data}")).unwrap();
    fs::write(
        root.join("init.json"),
        "\u{feff}{\"plugins\":[{\"folder\":\"bom\",\"enabled\":true}]}",
    )
    .unwrap();
    assert_eq!(directory.load().unwrap().take_commands().len(), 1);
}

#[test]
fn toggling_plugins_preserves_load_order_and_changes_only_the_next_start() {
    let directory = TestDirectory::new();
    for name in ["first", "second", "new_plugin"] {
        directory.plugin(name, "");
    }
    directory.init(
        json!({"plugins":[{"folder":"second","enabled":true},{"folder":"first","enabled":false}]}),
    );
    let system = directory.load().unwrap();
    assert!(
        system
            .catalog
            .borrow_mut()
            .set_enabled("first", true)
            .unwrap()
    );
    assert!(
        system
            .catalog
            .borrow_mut()
            .set_enabled("second", false)
            .unwrap()
    );
    assert!(
        system
            .catalog
            .borrow_mut()
            .set_enabled("new_plugin", true)
            .unwrap()
    );
    let init: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(directory.fs.plugins_path().join("init.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        init["plugins"],
        json!([
            {"folder":"second","enabled":false},{"folder":"first","enabled":true},{"folder":"new_plugin","enabled":true}
        ])
    );
    assert!(
        system
            .plugins()
            .iter()
            .any(|plugin| plugin.folder == "second" && plugin.loaded && !plugin.enabled)
    );
    assert!(
        system
            .plugins()
            .iter()
            .any(|plugin| plugin.folder == "first" && !plugin.loaded && plugin.enabled)
    );
    let next = directory.load().unwrap();
    assert!(
        next.plugins()
            .iter()
            .all(|plugin| plugin.loaded == plugin.enabled)
    );
}

#[test]
fn activation_write_failure_keeps_the_previous_choice_and_unknown_plugins_are_rejected() {
    let directory = TestDirectory::new();
    directory.plugin("known", "");
    directory.init(json!({"plugins":[{"folder":"known","enabled":true}]}));
    let system = directory.load().unwrap();
    let path = directory.fs.plugins_path().join("init.json");
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(
        system
            .catalog
            .borrow_mut()
            .set_enabled("known", false)
            .is_err()
    );
    assert!(
        system
            .catalog
            .borrow_mut()
            .set_enabled("../known", false)
            .is_err()
    );
    assert!(system.plugins()[0].enabled);
}

#[test]
fn plugin_settings_include_only_namespaced_saved_differences_and_reset_removes_the_override() {
    use crate::plugin_preferences::{PluginPreferences, PreferenceValue};
    let directory = TestDirectory::new();
    directory.plugin("demo", "");
    fs::write(
        directory.fs.plugins_path().join("demo/data.json"),
        json!({
            "name":"Demo","version":"1","description":"Description",
            "settings":{"enabled":false,"format":"default","count":10}
        })
        .to_string(),
    )
    .unwrap();
    directory.init(json!({"plugins":[]}));
    let system = directory.load().unwrap();
    let mut prefs = PluginPreferences::load(directory.fs.clone());
    prefs
        .set("demo.enabled".into(), PreferenceValue::Bool(false))
        .unwrap();
    prefs
        .set("demo.format".into(), PreferenceValue::Text("custom".into()))
        .unwrap();
    prefs
        .set("demo.custom".into(), PreferenceValue::Integer(42))
        .unwrap();
    prefs
        .set("demox.format".into(), PreferenceValue::Text("other".into()))
        .unwrap();
    let settings = system.catalog.borrow().settings("demo", &prefs).unwrap();
    assert_eq!(settings.len(), 2);
    assert_eq!(settings[0].key, "custom");
    assert_eq!(settings[0].default, None);
    assert_eq!(
        settings[1].default,
        Some(PreferenceValue::Text("default".into()))
    );
    assert!(
        system
            .catalog
            .borrow()
            .set_setting("demo", "format", PreferenceValue::Integer(1), &mut prefs)
            .is_err()
    );
    assert!(
        system
            .catalog
            .borrow()
            .set_setting(
                "missing",
                "format",
                PreferenceValue::Text("x".into()),
                &mut prefs
            )
            .is_err()
    );
    system
        .catalog
        .borrow()
        .set_setting(
            "demo",
            "format",
            PreferenceValue::Text("default".into()),
            &mut prefs,
        )
        .unwrap();
    assert!(prefs.get("demo.format").is_none());
    assert!(
        system
            .catalog
            .borrow()
            .reset_setting("demo", "custom", &mut prefs)
            .unwrap()
    );
    assert!(
        system
            .catalog
            .borrow()
            .settings("demo", &prefs)
            .unwrap()
            .is_empty()
    );
    assert!(prefs.get("demox.format").is_some());
}

#[test]
fn a_plugin_can_change_its_next_start_choice_during_initialization() {
    let directory = TestDirectory::new();
    directory.plugin("self", "editor.plugins.set_enabled('self', false)");
    directory.init(json!({"plugins":[{"folder":"self","enabled":true}]}));
    let system = directory.load().unwrap();
    assert!(system.plugins()[0].loaded);
    assert!(!system.plugins()[0].enabled);
    assert!(!directory.load().unwrap().plugins()[0].loaded);
}

#[test]
fn reordering_is_persisted_and_the_next_start_executes_enabled_plugins_in_that_order() {
    let directory = TestDirectory::new();
    for name in ["a_first", "z_second", "m_disabled", "b_unlisted"] {
        directory.plugin(name, &format!("editor.create_text('{name}')"));
    }
    directory.init(json!({"plugins":[
        {"folder":"z_second","enabled":true},{"folder":"a_first","enabled":true},{"folder":"m_disabled","enabled":false}
    ]}));
    let system = directory.load().unwrap();
    let folders = |system: &PluginsSystem| {
        system
            .plugins()
            .iter()
            .map(|plugin| plugin.folder.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        folders(&system),
        ["z_second", "a_first", "m_disabled", "b_unlisted"]
    );
    let _ = system.take_commands();
    assert!(
        system
            .catalog
            .borrow_mut()
            .move_plugin("a_first", 0)
            .unwrap()
    );
    assert!(
        system
            .catalog
            .borrow_mut()
            .move_plugin("m_disabled", 1)
            .unwrap()
    );
    assert!(system.catalog.borrow().restart_required());
    assert!(system.take_commands().is_empty());
    let next = directory.load().unwrap();
    assert_eq!(
        folders(&next),
        ["a_first", "m_disabled", "z_second", "b_unlisted"]
    );
    let text: Vec<_> = next
        .take_commands()
        .into_iter()
        .filter_map(|command| match command {
            UiCommand::Create { node, .. } => match node.content {
                UiContent::Text { text, .. } => Some(text),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(text, ["a_first", "z_second"]);
    assert!(!next.catalog.borrow().restart_required());
    assert!(!next.plugins()[1].enabled && !next.plugins()[3].enabled);
    system
        .catalog
        .borrow_mut()
        .move_plugin("z_second", 0)
        .unwrap();
    assert!(!system.catalog.borrow().restart_required());
}

#[test]
fn invalid_reorders_and_failed_writes_leave_the_order_unchanged() {
    let directory = TestDirectory::new();
    directory.plugin("a", "");
    directory.plugin("b", "");
    directory
        .init(json!({"plugins":[{"folder":"b","enabled":true},{"folder":"a","enabled":false}]}));
    let system = directory.load().unwrap();
    let path = directory.fs.plugins_path().join("init.json");
    let contents = fs::read(&path).unwrap();
    assert!(!system.catalog.borrow_mut().move_plugin("b", 0).unwrap());
    assert!(system.catalog.borrow_mut().move_plugin("b", 2).is_err());
    assert!(system.catalog.borrow_mut().move_plugin("../a", 0).is_err());
    assert_eq!(fs::read(&path).unwrap(), contents);
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(system.catalog.borrow_mut().move_plugin("a", 0).is_err());
    assert_eq!(system.plugins()[0].folder, "b");
    assert_eq!(system.plugins()[1].folder, "a");
    assert!(!system.catalog.borrow().restart_required());
}

#[test]
fn enabling_an_unlisted_plugin_preserves_the_visible_order_and_other_disabled_entries() {
    let directory = TestDirectory::new();
    for name in ["known", "a_unlisted", "z_unlisted"] {
        directory.plugin(name, "");
    }
    directory.init(json!({"plugins":[{"folder":"known","enabled":true}]}));
    let system = directory.load().unwrap();
    system
        .catalog
        .borrow_mut()
        .set_enabled("z_unlisted", true)
        .unwrap();
    assert_eq!(
        system
            .plugins()
            .iter()
            .map(|plugin| plugin.folder.clone())
            .collect::<Vec<_>>(),
        ["known", "a_unlisted", "z_unlisted"]
    );
    let next = directory.load().unwrap();
    assert_eq!(next.plugins()[1].folder, "a_unlisted");
    assert!(!next.plugins()[1].enabled);
    assert!(next.plugins()[2].enabled);
}

#[test]
fn explicit_plugin_exports_follow_the_configured_execution_order() {
    let directory = TestDirectory::new();
    directory.plugin(
        "provider",
        "editor.plugins.export('example',{answer=function() return 42 end})",
    );
    directory.plugin(
        "consumer",
        "local api=editor.plugins.require('example');editor.create_text(tostring(api.answer()))",
    );
    directory.init(json!({"plugins":[{"folder":"provider","enabled":true},{"folder":"consumer","enabled":true}]}));
    let system = directory.load().unwrap();
    assert!(system.take_commands().into_iter().any(|command|matches!(command,UiCommand::Create {node,..} if matches!(&node.content,UiContent::Text {text,..} if text=="42"))));
    system
        .catalog
        .borrow_mut()
        .move_plugin("consumer", 0)
        .unwrap();
    let system = directory.load().unwrap();
    let error = system.plugins()[0].load_error.clone().unwrap();
    assert!(!system.plugins()[0].loaded);
    assert!(system.plugins()[1].loaded);
    assert!(error.contains("Plugin API 'example'") && error.contains("plugins/init.json"));
}

#[test]
fn failed_startup_restores_registrations_and_shared_environment_for_following_plugins() {
    let directory = TestDirectory::new();
    directory.plugin("first", "shared = 'preserved'; editor.create_text('first')");
    directory.plugin(
        "broken",
        r#"
        shared = 'changed'
        leaked = true
        editor.custom = true
        editor.create_button({}, function() error('leaked handler') end)
        editor.after(0, function() error('leaked timer') end)
        editor.register_command('reusable.command', function() end)
        editor.bind_key('Ctrl+K', 'reusable.command')
        editor.plugins.export('reusable', {})
        editor.plugins.register_settings('broken', function() end)
        package.loaded['failed_module'] = true
        editor.plugins.require = function() return 'corrupted' end
        error('startup failed')
    "#,
    );
    directory.plugin(
        "last",
        r#"
        assert(shared == 'preserved' and leaked == nil and editor.custom == nil)
        assert(package.loaded['failed_module'] == nil)
        assert(not pcall(editor.plugins.require, 'reusable'))
        editor.register_command('reusable.command', function() end)
        editor.bind_key('Ctrl+K', 'reusable.command')
        editor.plugins.export('reusable', {answer=42})
        editor.plugins.register_settings('broken', function() end)
        local plugins = editor.plugins.list()
        assert(not plugins[2].loaded and plugins[2].error:find('startup failed'))
        editor.create_text('last')
    "#,
    );
    directory.init(json!({"plugins":[
        {"folder":"first","enabled":true},
        {"folder":"broken","enabled":true},
        {"folder":"last","enabled":true}
    ]}));
    let mut system = directory.load().unwrap();
    let plugins = system.plugins();
    assert!(plugins[0].loaded && plugins[2].loaded, "{plugins:?}");
    assert!(plugins[1].enabled && !plugins[1].loaded);
    drop(plugins);
    assert!(!system.catalog.borrow().restart_required());
    let commands = system.take_commands();
    assert_eq!(commands.len(), 2);
    for (command, expected) in commands.into_iter().zip(["first", "last"]) {
        assert!(
            matches!(command, UiCommand::Create {node,..} if matches!(&node.content, UiContent::Text{text,..} if text == expected))
        );
    }
    system.tick(Instant::now() + Duration::from_secs(1));
    assert!(system.take_commands().is_empty());
}

#[test]
fn bad_syntax_and_invalid_ui_do_not_block_other_plugins() {
    let directory = TestDirectory::new();
    directory.plugin("syntax_error", "this is not valid lua !!!");
    directory.plugin(
        "bad_ui",
        "editor.create_text('discarded'); editor.create_text('invalid',{parent=999999})",
    );
    directory.plugin("good", "editor.create_text('valid')");
    directory.init(json!({"plugins":[
        {"folder":"syntax_error","enabled":true},
        {"folder":"bad_ui","enabled":true},
        {"folder":"good","enabled":true}
    ]}));
    let system = directory.load().unwrap();
    let plugins = system.plugins();
    assert!(!plugins[0].loaded && plugins[0].load_error.is_some());
    assert!(
        !plugins[1].loaded
            && plugins[1]
                .load_error
                .as_ref()
                .unwrap()
                .contains("Invalid plugin UI")
    );
    assert!(plugins[2].loaded);
    let commands = system.take_commands();
    assert_eq!(commands.len(), 1);
    assert!(
        matches!(&commands[0], UiCommand::Create{node,..} if matches!(&node.content, UiContent::Text{text,..} if text == "valid"))
    );
}

#[test]
fn corrupt_or_missing_init_enables_only_the_default_interface_plugin() {
    for source in [
        None,
        Some("broken"),
        Some(r#"{"plugins":[{"folder":"../invalid","enabled":true}]}"#),
    ] {
        let directory = TestDirectory::new();
        directory.plugin("default", "editor.create_text('interface')");
        directory.plugin("other", "error('must not auto-enable')");
        if let Some(source) = source {
            fs::write(directory.fs.plugins_path().join("init.json"), source).unwrap();
        }
        let system = directory.load().unwrap();
        assert!(system.plugins()[0].loaded && system.plugins()[0].folder == "default");
        assert!(!system.plugins()[1].enabled);
        assert_eq!(system.take_commands().len(), 1);
        let init: serde_json::Value = serde_json::from_slice(
            &fs::read(directory.fs.plugins_path().join("init.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            init,
            json!({"plugins":[{"folder":"default","enabled":true}]})
        );
    }
}

#[test]
fn invalid_disabled_metadata_does_not_prevent_a_valid_plugin_from_loading() {
    let directory = TestDirectory::new();
    directory.plugin("disabled", "error('must not run')");
    directory.plugin("active", "editor.create_text('active')");
    let path = directory.fs.plugins_path().join("disabled/data.json");
    fs::write(&path, "{invalid metadata").unwrap();
    directory.init(json!({"plugins":[
        {"folder":"disabled","enabled":false},
        {"folder":"active","enabled":true}
    ]}));
    let system = directory.load().unwrap();
    let plugins = system.plugins();
    assert!(!plugins[0].enabled && !plugins[0].loaded);
    assert!(
        plugins[0]
            .load_error
            .as_ref()
            .unwrap()
            .contains("data.json")
    );
    assert!(plugins[1].loaded);
    assert_eq!(system.take_commands().len(), 1);
    assert_eq!(fs::read_to_string(path).unwrap(), "{invalid metadata");
}
