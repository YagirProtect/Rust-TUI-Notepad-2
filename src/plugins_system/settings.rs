use super::PluginCatalog;
use super::c_plugin_setting::PluginSetting;
use crate::plugin_preferences::{PluginPreferences, PreferenceValue};
use std::io;

impl PluginCatalog {
    pub(crate) fn settings_with_defaults(
        &self,
        folder: &str,
        preferences: &PluginPreferences,
    ) -> io::Result<Vec<PluginSetting>> {
        let plugin = self.plugin(folder)?;
        let mut settings: std::collections::BTreeMap<_, _> = plugin
            .data
            .settings
            .iter()
            .map(|(key, value)| {
                (
                    key.clone(),
                    PluginSetting {
                        key: key.clone(),
                        value: value.clone(),
                        default: Some(value.clone()),
                    },
                )
            })
            .collect();
        for setting in self.settings(folder, preferences)? {
            settings.insert(setting.key.clone(), setting);
        }
        Ok(settings.into_values().collect())
    }

    pub(crate) fn settings(
        &self,
        folder: &str,
        preferences: &PluginPreferences,
    ) -> io::Result<Vec<PluginSetting>> {
        let plugin = self.plugin(folder)?;
        let prefix = format!("{folder}.");
        Ok(preferences
            .entries()
            .filter_map(|(key, value)| {
                let key = key.strip_prefix(&prefix)?;
                let default = plugin.data.settings.get(key);
                (Some(value) != default).then(|| PluginSetting {
                    key: key.to_owned(),
                    value: value.clone(),
                    default: default.cloned(),
                })
            })
            .collect())
    }

    pub(crate) fn set_setting(
        &self,
        folder: &str,
        key: &str,
        value: PreferenceValue,
        preferences: &mut PluginPreferences,
    ) -> io::Result<()> {
        let plugin = self.plugin(folder)?;
        let full_key = format!("{folder}.{key}");
        let default = plugin.data.settings.get(key);
        let expected = default
            .or_else(|| preferences.get(&full_key))
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::NotFound, format!("Unknown setting '{key}'"))
            })?;
        if std::mem::discriminant(expected) != std::mem::discriminant(&value) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Setting type must match its default or saved value",
            ));
        }
        if default == Some(&value) {
            preferences.delete(&full_key)?;
            return Ok(());
        }
        preferences.set(full_key, value)
    }

    pub(crate) fn reset_setting(
        &self,
        folder: &str,
        key: &str,
        preferences: &mut PluginPreferences,
    ) -> io::Result<bool> {
        self.plugin(folder)?;
        preferences.delete(&format!("{folder}.{key}"))
    }
}
