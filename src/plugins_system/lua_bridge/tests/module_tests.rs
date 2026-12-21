use super::support::new_bridge;
use crate::{configuration::tests::support::TestConfiguration, contracts::UiNodeId};

#[test]
fn delimiter_pairs_cycle_colors_and_ignore_quoted_or_commented_symbols() {
    let bridge = new_bridge(
        UiNodeId(1),
        crate::command_system::tests::support::command_system(),
    )
    .unwrap();
    bridge
        .execute_script(
            include_str!("syntax_delimiters_tests.lua"),
            "syntax_delimiters_tests.lua",
        )
        .unwrap();
}

#[test]
fn syntax_rules_cover_all_languages_and_keep_unicode_character_coordinates() {
    let bridge = new_bridge(
        UiNodeId(1),
        crate::command_system::tests::support::command_system(),
    )
    .unwrap();
    bridge
        .execute_script(
            include_str!("syntax_highlighter_tests.lua"),
            "syntax_highlighter_tests.lua",
        )
        .unwrap();
}

#[test]
fn require_loads_namespaced_modules_and_init_once_from_unicode_plugin_paths() {
    let fixture = TestConfiguration::new();
    let root = fixture.file_system.plugins_path().join("модули");
    let files = crate::file_system::c_file_system::FileSystem::new(Some(root)).unwrap();
    let one = files.plugins_path().join("one");
    let two = files.plugins_path().join("two");
    std::fs::create_dir_all(one.join("rules")).unwrap();
    std::fs::create_dir_all(&two).unwrap();
    std::fs::write(
        one.join("rules/init.lua"),
        "\u{feff}loads = (loads or 0) + 1; return {answer=42}",
    )
    .unwrap();
    std::fs::write(two.join("rules.lua"), "return {answer=7}").unwrap();
    std::fs::write(one.join("broken.lua"), "this is invalid Lua").unwrap();
    let bridge = new_bridge(
        UiNodeId(1),
        crate::command_system::tests::support::command_system(),
    )
    .unwrap();
    bridge.configure_modules(files).unwrap();
    bridge
        .execute_script(
            r#"
        local one = require('one.rules')
        assert(one.answer == 42 and one == require('one.rules') and loads == 1)
        assert(require('two.rules').answer == 7)
        assert(not pcall(require, 'one.missing'))
        local ok, error = pcall(require, 'one.broken')
        assert(not ok and tostring(error):find('broken.lua', 1, true))
    "#,
            "module_tests.lua",
        )
        .unwrap();
}
