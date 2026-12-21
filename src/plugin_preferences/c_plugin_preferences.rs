use super::PreferenceValue;
use crate::file_system::c_file_system::FileSystem;
use std::collections::BTreeMap;
use std::io;

// Flat preference key/value pairs. This service does not know the editor settings schema.
pub(crate) struct PluginPreferences {
    file_system: FileSystem,
    values: BTreeMap<String, PreferenceValue>,
}

impl PluginPreferences {
    pub(crate) fn load(file_system: FileSystem) -> Self {
        let path = file_system.plugin_prefs_path();
        let values = file_system.load_json_or_default(&path, BTreeMap::new());
        Self {
            file_system,
            values,
        }
    }

    pub(crate) fn get(&self, key: &str) -> Option<&PreferenceValue> {
        self.values.get(key)
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = (&str, &PreferenceValue)> {
        self.values.iter().map(|(key, value)| (key.as_str(), value))
    }

    pub(crate) fn set(&mut self, key: String, value: PreferenceValue) -> io::Result<()> {
        if matches!(value, PreferenceValue::Number(number) if !number.is_finite()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Preference number must be finite",
            ));
        }
        if self.values.get(&key) == Some(&value) {
            return Ok(());
        }
        let mut values = self.values.clone();
        values.insert(key, value);
        self.save(values)
    }

    pub(crate) fn delete(&mut self, key: &str) -> io::Result<bool> {
        if !self.values.contains_key(key) {
            return Ok(false);
        }
        let mut values = self.values.clone();
        values.remove(key);
        self.save(values)?;
        Ok(true)
    }

    fn save(&mut self, values: BTreeMap<String, PreferenceValue>) -> io::Result<()> {
        self.file_system
            .save_json(&self.file_system.plugin_prefs_path(), &values)?;
        self.values = values;
        Ok(())
    }
}
