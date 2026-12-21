use crate::file_system::c_file_system::FileSystem;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

struct TestDirectory {
    path: PathBuf,
    parent: PathBuf,
}

impl TestDirectory {
    fn new() -> Self {
        let parent = std::env::temp_dir().canonicalize().unwrap();
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        loop {
            let index = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(
                "notepad2-fs-tests-{}-{timestamp}-{index}",
                std::process::id(),
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self { path, parent },
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("Could not create test directory: {error}"),
            }
        }
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        // Only remove the unique directory created by this test helper.
        assert_eq!(self.path.parent(), Some(self.parent.as_path()));
        assert!(
            self.path
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("notepad2-fs-tests-")
        );
        fs::remove_dir_all(&self.path).expect("Could not clean up test directory");
    }
}

#[test]
fn constructor_creates_root_and_plugins_directory() {
    let directory = TestDirectory::new();
    let root = directory.path.join("nested").join("app");
    FileSystem::new(Some(root.clone())).unwrap();
    assert!(root.join("plugins").is_dir());
}

#[test]
fn preparing_existing_directories_preserves_their_contents() {
    let directory = TestDirectory::new();
    let file_system = FileSystem::new(Some(directory.path.clone())).unwrap();
    let plugin = directory.path.join("plugins").join("example.lua");
    fs::write(&plugin, "plugin contents").unwrap();

    file_system.prepare_directories().unwrap();
    file_system.prepare_directories().unwrap();
    FileSystem::new(Some(directory.path.clone())).unwrap();
    assert_eq!(fs::read_to_string(plugin).unwrap(), "plugin contents");
}

#[test]
fn constructor_returns_error_when_a_file_blocks_directory_creation() {
    let directory = TestDirectory::new();
    let root_file = directory.path.join("root-file");
    fs::write(&root_file, "keep root").unwrap();
    assert!(FileSystem::new(Some(root_file.clone())).is_err());
    assert_eq!(fs::read_to_string(root_file).unwrap(), "keep root");

    let plugins_file = directory.path.join("plugins");
    fs::write(&plugins_file, "keep plugins").unwrap();
    assert!(FileSystem::new(Some(directory.path.clone())).is_err());
    assert_eq!(fs::read_to_string(plugins_file).unwrap(), "keep plugins");
}

#[test]
fn saving_and_loading_preserves_utf8_and_line_endings() {
    let directory = TestDirectory::new();
    let file_system = FileSystem::new(Some(directory.path.clone())).unwrap();
    let path = directory.path.join("документ 🦀.txt");

    for text in [
        "",
        "plain text",
        "Привет 🦀\ne\u{301}\n",
        "a\r\nb\r\n",
        "\n\n",
        "a\0b",
    ] {
        file_system.save_text(&path, text).unwrap();
        assert_eq!(fs::read(&path).unwrap(), text.as_bytes());
        assert_eq!(file_system.load_text(&path).unwrap(), text);
    }
}

#[test]
fn saving_shorter_or_empty_text_truncates_the_previous_contents() {
    let directory = TestDirectory::new();
    let file_system = FileSystem::new(Some(directory.path.clone())).unwrap();
    let path = directory.path.join("document.txt");
    file_system
        .save_text(&path, "a much longer document")
        .unwrap();
    file_system.save_text(&path, "abc").unwrap();
    assert_eq!(file_system.load_text(&path).unwrap(), "abc");
    assert_eq!(fs::metadata(&path).unwrap().len(), 3);
    file_system.save_text(&path, "").unwrap();
    assert_eq!(fs::metadata(&path).unwrap().len(), 0);
}

#[test]
fn document_paths_can_be_outside_the_application_root() {
    let directory = TestDirectory::new();
    let root = directory.path.join("app");
    let file_system = FileSystem::new(Some(root.clone())).unwrap();
    let path = directory.path.join("external-document.txt");
    file_system.save_text(&path, "external").unwrap();
    assert_eq!(file_system.load_text(&path).unwrap(), "external");
    assert!(path.is_file());
    assert!(!root.join("external-document.txt").exists());
}

#[test]
fn missing_files_and_missing_parent_directories_return_errors() {
    let directory = TestDirectory::new();
    let file_system = FileSystem::new(Some(directory.path.clone())).unwrap();
    let missing_file = directory.path.join("missing.txt");
    assert_eq!(
        file_system.load_text(&missing_file).unwrap_err().kind(),
        ErrorKind::NotFound
    );
    let missing_parent = directory.path.join("missing-parent");
    assert_eq!(
        file_system
            .save_text(&missing_parent.join("document.txt"), "text")
            .unwrap_err()
            .kind(),
        ErrorKind::NotFound,
    );
    assert!(!missing_parent.exists());
}

#[test]
fn loading_invalid_utf8_returns_invalid_data() {
    let directory = TestDirectory::new();
    let file_system = FileSystem::new(Some(directory.path.clone())).unwrap();
    let path = directory.path.join("invalid.txt");
    fs::write(&path, [0xff, 0xfe]).unwrap();
    assert_eq!(
        file_system.load_text(&path).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
}

#[test]
fn directories_cannot_be_loaded_or_overwritten_as_files() {
    let directory = TestDirectory::new();
    let file_system = FileSystem::new(Some(directory.path.clone())).unwrap();
    let plugins = directory.path.join("plugins");
    assert!(file_system.load_text(&plugins).is_err());
    assert!(file_system.save_text(&plugins, "text").is_err());
    assert!(plugins.is_dir());
}

#[test]
fn default_root_is_the_process_working_directory() {
    const CHILD_DIRECTORY: &str = "NOTEPAD2_FS_TEST_CHILD_DIRECTORY";
    if let Some(path) = std::env::var_os(CHILD_DIRECTORY) {
        let expected = PathBuf::from(path);
        assert_eq!(
            std::env::current_dir().unwrap().canonicalize().unwrap(),
            expected
        );
        FileSystem::new(None).unwrap();
        assert!(expected.join("plugins").is_dir());
        return;
    }

    // A child process avoids changing the working directory of parallel tests.
    let directory = TestDirectory::new();
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "file_system::tests::c_file_system_tests::default_root_is_the_process_working_directory",
            "--nocapture",
        ])
        .current_dir(&directory.path)
        .env(CHILD_DIRECTORY, &directory.path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(directory.path.join("plugins").is_dir());
}
