use super::PluginData;

#[derive(Debug, Clone)]
pub struct Plugin {
    pub folder: String,
    pub data: PluginData,
    pub enabled: bool,
    pub loaded: bool,
    pub load_error: Option<String>,
}
