mod c_configuration;
mod c_editor_settings;
mod c_settings;

pub(crate) use c_configuration::Configuration;
pub(crate) use c_editor_settings::EditorSettings;
pub(crate) use c_settings::Settings;

#[cfg(test)]
pub(crate) mod tests;
