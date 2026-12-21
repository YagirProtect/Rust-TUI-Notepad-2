use super::super::Configuration;
use crate::file_system::c_file_system::FileSystem;
use std::{
    cell::RefCell,
    path::PathBuf,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

pub(crate) struct TestConfiguration {
    pub(crate) file_system: FileSystem,
    pub(crate) store: Rc<RefCell<Configuration>>,
    pub(crate) preferences: Rc<RefCell<crate::plugin_preferences::PluginPreferences>>,
    pub(crate) catalog: Rc<RefCell<crate::plugins_system::PluginCatalog>>,
    directory: PathBuf,
}

impl TestConfiguration {
    pub(crate) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let parent = std::env::temp_dir().canonicalize().unwrap();
        let directory = parent.join(format!(
            "notepad2-config-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let file_system = FileSystem::new(Some(directory.clone())).unwrap();
        let store = Rc::new(RefCell::new(Configuration::load(file_system.clone())));
        let preferences = Rc::new(RefCell::new(
            crate::plugin_preferences::PluginPreferences::load(file_system.clone()),
        ));
        let catalog = Rc::new(RefCell::new(
            crate::plugins_system::PluginCatalog::load(file_system.clone()).unwrap(),
        ));
        Self {
            file_system,
            store,
            preferences,
            catalog,
            directory,
        }
    }
}

impl Drop for TestConfiguration {
    fn drop(&mut self) {
        assert_eq!(
            self.directory.parent(),
            Some(std::env::temp_dir().canonicalize().unwrap().as_path())
        );
        assert!(
            self.directory
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("notepad2-config-")
        );
        std::fs::remove_dir_all(&self.directory).unwrap();
    }
}
