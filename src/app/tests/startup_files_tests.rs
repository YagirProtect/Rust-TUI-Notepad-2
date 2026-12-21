use super::new_document_tests::pump;
use super::support::NoGraphicalDialog;
use crate::app::App;
use crate::application_arguments::ApplicationArguments;
use crate::configuration::tests::support::TestConfiguration;
use crate::contracts::UiNodeId;
use crate::plugins_system::PluginsSystem;
use crate::plugins_system::lua_bridge::LuaBridge;
use std::rc::Rc;

#[test]
fn startup_paths_open_separate_documents_and_missing_files_do_not_block_the_rest() {
    let fixture = TestConfiguration::new();
    let root = fixture
        .file_system
        .config_path()
        .parent()
        .unwrap()
        .to_path_buf();
    std::fs::write(root.join("one file.txt"), "First").unwrap();
    std::fs::write(root.join("два.txt"), "Second").unwrap();
    let arguments = Rc::new(ApplicationArguments::new(
        root.join("editor.exe"),
        root.clone(),
        vec![
            "one file.txt".into(),
            "missing.txt".into(),
            "два.txt".into(),
        ],
    ));
    let bridge = LuaBridge::new(
        arguments,
        UiNodeId(1),
        crate::command_system::tests::support::command_system(),
        fixture.store.clone(),
        fixture.preferences.clone(),
        fixture.catalog.clone(),
    )
    .unwrap();
    bridge
        .configure_modules(
            crate::file_system::c_file_system::FileSystem::new(Some(std::path::PathBuf::from(
                env!("CARGO_MANIFEST_DIR"),
            )))
            .unwrap(),
        )
        .unwrap();
    bridge.execute_script("local args=editor.app.arguments(); args[1]='changed'; assert(editor.app.arguments()[1]=='one file.txt')", "argument_snapshot.lua").unwrap();
    bridge
        .execute_script(
            include_str!("../../../plugins/default/plugin.lua"),
            "default.lua",
        )
        .unwrap();
    let plugins = PluginsSystem::from_test_bridge(bridge, fixture.catalog.clone());
    let mut app = App::with_services(
        fixture.file_system.clone(),
        plugins,
        Box::new(NoGraphicalDialog),
    )
    .unwrap();
    for _ in 0..4 {
        pump(&mut app);
    }
    let mut texts: Vec<_> = app
        .workspace
        .documents()
        .map(|document| document.text().join("\n"))
        .collect();
    texts.sort();
    assert_eq!(texts, ["First", "Second"]);
    assert!(app.ui_tree.nodes().any(|node| matches!(&node.content, crate::contracts::UiContent::Text {text,..} if text == "Error")));
}

#[test]
fn executable_location_finds_portable_resources_and_the_development_root() {
    let fixture = TestConfiguration::new();
    let root = fixture
        .file_system
        .config_path()
        .parent()
        .unwrap()
        .to_path_buf();
    std::fs::write(root.join("Cargo.toml"), "[package]").unwrap();
    let files = crate::file_system::c_file_system::FileSystem::for_executable(
        &root.join("target/debug/editor.exe"),
    )
    .unwrap();
    assert_eq!(files.plugins_path(), root.join("plugins"));
    let files =
        crate::file_system::c_file_system::FileSystem::for_executable(&root.join("editor.exe"))
            .unwrap();
    assert_eq!(files.config_path(), root.join("editor.config"));
}
