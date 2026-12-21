use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PluginData {
    pub name: String,
    pub version: String,
    pub description: String,
    #[serde(default)]
    pub(crate) settings:
        std::collections::BTreeMap<String, crate::plugin_preferences::PreferenceValue>,
}
