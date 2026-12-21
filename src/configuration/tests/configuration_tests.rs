use super::support::TestConfiguration;
use crate::configuration::{Configuration, Settings};

#[test]
fn defaults_are_created_and_typed_settings_survive_reload() {
    let fixture = TestConfiguration::new();
    assert!(!fixture.store.borrow().settings().editor.line_numbers);

    let mut settings = fixture.store.borrow().settings().clone();
    settings.editor.line_numbers = true;
    fixture.store.borrow_mut().save(settings).unwrap();

    let loaded = Configuration::load(fixture.file_system.clone());
    assert!(loaded.settings().editor.line_numbers);
    let saved: Settings =
        serde_json::from_str(&std::fs::read_to_string(fixture.file_system.config_path()).unwrap())
            .unwrap();
    assert!(saved.editor.line_numbers);
}

#[test]
fn missing_sections_and_fields_use_serde_defaults() {
    let fixture = TestConfiguration::new();
    for source in ["{}", r#"{"editor":{}}"#] {
        std::fs::write(fixture.file_system.config_path(), source).unwrap();
        let loaded = Configuration::load(fixture.file_system.clone());
        assert_eq!(loaded.settings(), &Settings::default());
    }
}

#[test]
fn malformed_configuration_is_backed_up_and_recovered_with_defaults() {
    let fixture = TestConfiguration::new();
    for source in [
        "broken json",
        "false",
        "null",
        r#"{"editor":{"line_numbers":"yes"}}"#,
    ] {
        std::fs::write(fixture.file_system.config_path(), source).unwrap();
        let recovered = Configuration::load(fixture.file_system.clone());
        assert_eq!(recovered.settings(), &Settings::default());
        let root = fixture
            .file_system
            .config_path()
            .parent()
            .unwrap()
            .to_path_buf();
        assert!(std::fs::read_dir(root).unwrap().any(|entry| {
            let path = entry.unwrap().path();
            path.extension().is_some_and(|extension| extension == "bak")
                && std::fs::read_to_string(path).unwrap() == source
        }));
    }
}

#[test]
fn failed_save_keeps_the_current_settings_and_cleans_up_the_temporary_file() {
    let fixture = TestConfiguration::new();
    let path = fixture.file_system.config_path();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    let mut settings = fixture.store.borrow().settings().clone();
    settings.editor.line_numbers = true;
    assert!(fixture.store.borrow_mut().save(settings).is_err());
    assert!(!fixture.store.borrow().settings().editor.line_numbers);
    assert!(
        std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .all(|entry| entry
                .unwrap()
                .path()
                .extension()
                .is_none_or(|extension| extension != "tmp"))
    );
}
