use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PluginConfig {
    pub folder: String,
    pub enabled: bool,
}
