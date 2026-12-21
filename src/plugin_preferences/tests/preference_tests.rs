use crate::{
    configuration::tests::support::TestConfiguration,
    plugin_preferences::{PluginPreferences, PreferenceValue},
};

#[test]
fn string_number_and_boolean_values_survive_reload_as_flat_keys() {
    let fixture = TestConfiguration::new();
    let values = [
        ("clock.format", PreferenceValue::Text("Привет 🦀".into())),
        ("clock.enabled", PreferenceValue::Bool(true)),
        ("clock.interval", PreferenceValue::Integer(1000)),
        ("clock.scale", PreferenceValue::Number(1.5)),
    ];
    for (key, value) in &values {
        fixture
            .preferences
            .borrow_mut()
            .set((*key).to_owned(), value.clone())
            .unwrap();
    }
    let loaded = PluginPreferences::load(fixture.file_system.clone());
    for (key, value) in &values {
        assert_eq!(loaded.get(key), Some(value));
    }
    let saved = std::fs::read_to_string(fixture.file_system.plugin_prefs_path()).unwrap();
    assert!(saved.contains("\"clock.format\""));
    assert!(!fixture.store.borrow().settings().editor.line_numbers);
}

#[test]
fn deleting_a_key_is_persistent_and_missing_keys_are_unchanged() {
    let fixture = TestConfiguration::new();
    fixture
        .preferences
        .borrow_mut()
        .set("my_plugin.key".into(), PreferenceValue::Integer(42))
        .unwrap();
    assert!(
        fixture
            .preferences
            .borrow_mut()
            .delete("my_plugin.key")
            .unwrap()
    );
    assert!(!fixture.preferences.borrow_mut().delete("missing").unwrap());
    let loaded = PluginPreferences::load(fixture.file_system.clone());
    assert!(loaded.get("my_plugin.key").is_none());
}

#[test]
fn failed_prefs_write_preserves_memory_and_editor_settings_file() {
    let fixture = TestConfiguration::new();
    fixture
        .preferences
        .borrow_mut()
        .set("key".into(), PreferenceValue::Bool(false))
        .unwrap();
    let config = std::fs::read(fixture.file_system.config_path()).unwrap();
    let path = fixture.file_system.plugin_prefs_path();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(
        fixture
            .preferences
            .borrow_mut()
            .set("key".into(), PreferenceValue::Bool(true))
            .is_err()
    );
    assert!(fixture.preferences.borrow_mut().delete("key").is_err());
    assert_eq!(
        fixture.preferences.borrow().get("key"),
        Some(&PreferenceValue::Bool(false))
    );
    assert_eq!(
        std::fs::read(fixture.file_system.config_path()).unwrap(),
        config
    );
}

#[test]
fn invalid_prefs_are_preserved_before_recovery_and_invalid_numbers_cannot_be_saved() {
    let fixture = TestConfiguration::new();
    for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(
            fixture
                .preferences
                .borrow_mut()
                .set("number".into(), PreferenceValue::Number(number))
                .is_err()
        );
    }
    for source in [
        "broken",
        "[]",
        r#"{"nested":{"not":"flat"}}"#,
        r#"{"value":null}"#,
    ] {
        std::fs::write(fixture.file_system.plugin_prefs_path(), source).unwrap();
        let loaded = PluginPreferences::load(fixture.file_system.clone());
        assert!(loaded.get("value").is_none());
        assert_eq!(
            std::fs::read_to_string(fixture.file_system.plugin_prefs_path()).unwrap(),
            "{}"
        );
        let root = fixture
            .file_system
            .plugin_prefs_path()
            .parent()
            .unwrap()
            .to_path_buf();
        assert!(std::fs::read_dir(root).unwrap().any(|entry| {
            let path = entry.unwrap().path();
            path.extension().is_some_and(|extension| extension == "bak")
                && std::fs::read(path).unwrap() == source.as_bytes()
        }));
    }
}
