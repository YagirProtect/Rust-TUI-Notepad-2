use super::c_plugin_config::PluginConfig;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PluginsInit {
    #[serde(deserialize_with = "deserialize_plugins")]
    pub plugins: Vec<PluginConfig>,
}

fn deserialize_plugins<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<PluginConfig>, D::Error> {
    use serde::de::Error;
    use std::collections::HashSet;
    use std::path::{Component, Path};
    let plugins = Vec::<PluginConfig>::deserialize(deserializer)?;
    let mut seen = HashSet::new();
    for entry in &plugins {
        if entry.folder.contains(['/', '\\'])
            || !matches!(
                Path::new(&entry.folder).components().next(),
                Some(Component::Normal(_))
            )
        {
            return Err(D::Error::custom(format!(
                "invalid plugin folder name '{}'",
                entry.folder
            )));
        }
        if !seen.insert(&entry.folder) {
            return Err(D::Error::custom(format!(
                "duplicate plugin '{}'",
                entry.folder
            )));
        }
    }
    Ok(plugins)
}
