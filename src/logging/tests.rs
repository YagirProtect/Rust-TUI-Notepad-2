use super::initialization::initialize_at;
use crate::configuration::tests::support::TestConfiguration;
use std::{path::PathBuf, process::Command};

#[test]
fn logging_uses_a_fallback_and_reports_total_failure_without_exiting_the_process() {
    let fixture = TestConfiguration::new();
    let root = fixture
        .file_system
        .config_path()
        .parent()
        .unwrap()
        .to_path_buf();
    std::fs::create_dir(root.join("primary.log")).unwrap();
    std::fs::create_dir(root.join("unavailable.log")).unwrap();
    for case in ["fallback", "unavailable"] {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "logging::tests::logging_subprocess_case",
                "--ignored",
            ])
            .env("NOTEPAD2_TEST_LOG_ROOT", &root)
            .env("NOTEPAD2_TEST_LOG_CASE", case)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert!(
        std::fs::read_to_string(root.join("fallback.log"))
            .unwrap()
            .contains("Still running")
    );
}

#[test]
#[ignore = "Runs in a subprocess because yaglog initialization is process-global"]
fn logging_subprocess_case() {
    let root = PathBuf::from(std::env::var_os("NOTEPAD2_TEST_LOG_ROOT").unwrap());
    if std::env::var("NOTEPAD2_TEST_LOG_CASE").unwrap() == "fallback" {
        initialize_at(&root.join("primary.log"), &root.join("fallback.log")).unwrap();
        yaglog::Logger::log_info("Still running").unwrap();
    } else {
        assert!(initialize_at(&root.join("primary.log"), &root.join("unavailable.log")).is_err());
    }
}
