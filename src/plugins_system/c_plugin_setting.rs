use crate::plugin_preferences::PreferenceValue;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PluginSetting {
    pub(crate) key: String,
    pub(crate) value: PreferenceValue,
    pub(crate) default: Option<PreferenceValue>,
}
