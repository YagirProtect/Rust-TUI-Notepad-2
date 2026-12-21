use crate::configuration::{Settings, tests::support::TestConfiguration};
use std::{fs, path::Path};

fn backup_count(path: &Path) -> usize {
    fs::read_dir(path.parent().unwrap())
        .unwrap()
        .filter(|entry| {
            entry
                .as_ref()
                .unwrap()
                .path()
                .extension()
                .is_some_and(|extension| extension == "bak")
        })
        .count()
}

#[test]
fn invalid_utf8_and_invalid_shapes_are_preserved_exactly_and_recovered_only_once() {
    let fixture = TestConfiguration::new();
    let path = fixture.file_system.config_path();
    for source in [
        b"\xff\xfeinvalid".as_slice(),
        b"null",
        b"false",
        b"{\"editor\":false}",
    ] {
        fs::write(&path, source).unwrap();
        let before = backup_count(&path);
        let loaded = fixture
            .file_system
            .load_json_or_default(&path, Settings::default());
        assert_eq!(loaded, Settings::default());
        assert_eq!(backup_count(&path), before + 1);
        assert!(fs::read_dir(path.parent().unwrap()).unwrap().any(|entry| {
            let backup = entry.unwrap().path();
            backup
                .extension()
                .is_some_and(|extension| extension == "bak")
                && fs::read(backup).unwrap() == source
        }));
        let reloaded = fixture
            .file_system
            .load_json_or_default(&path, Settings::default());
        assert_eq!(reloaded, loaded);
        assert_eq!(backup_count(&path), before + 1);
    }
}

#[test]
fn an_unreadable_settings_path_uses_defaults_without_replacing_it() {
    let fixture = TestConfiguration::new();
    let path = fixture.file_system.config_path();
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    let loaded = fixture
        .file_system
        .load_json_or_default(&path, Settings::default());
    assert_eq!(loaded, Settings::default());
    assert!(path.is_dir());
    assert!(fixture.file_system.save_json(&path, &loaded).is_err());
    assert_eq!(backup_count(&path), 0);
}

#[test]
fn valid_bom_json_is_loaded_without_rewriting_or_backing_up_the_original() {
    let fixture = TestConfiguration::new();
    let path = fixture.file_system.config_path();
    let source = "\u{feff}{\"editor\":{\"line_numbers\":true}}";
    fs::write(&path, source).unwrap();
    let loaded = fixture
        .file_system
        .load_json_or_default(&path, Settings::default());
    assert!(loaded.editor.line_numbers);
    assert_eq!(fs::read(&path).unwrap(), source.as_bytes());
    assert_eq!(backup_count(&path), 0);
}
