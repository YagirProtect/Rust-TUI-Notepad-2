use super::Settings;
use crate::file_system::c_file_system::FileSystem;
use std::io;

// Loads and saves typed settings without owning editor behavior.
pub(crate) struct Configuration {
    file_system: FileSystem,
    settings: Settings,
}

impl Configuration {
    pub(crate) fn load(file_system: FileSystem) -> Self {
        let path = file_system.config_path();
        let settings = file_system.load_json_or_default(&path, Settings::default());
        Self {
            file_system,
            settings,
        }
    }

    pub(crate) fn settings(&self) -> &Settings {
        &self.settings
    }

    pub(crate) fn save(&mut self, settings: Settings) -> io::Result<()> {
        if settings == self.settings {
            return Ok(());
        }
        self.file_system
            .save_json(&self.file_system.config_path(), &settings)?;
        self.settings = settings;
        Ok(())
    }
}
