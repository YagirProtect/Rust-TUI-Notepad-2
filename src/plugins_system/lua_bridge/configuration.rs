use super::LuaBridge;
use crate::configuration::{Configuration, EditorSettings, Settings};
use std::cell::RefCell;
use std::rc::Rc;

impl LuaBridge {
    pub(super) fn register_configuration_api(
        &self,
        editor: &mlua::Table,
        configuration: Rc<RefCell<Configuration>>,
    ) -> mlua::Result<()> {
        let api = self.lua.create_table()?;
        let reader = Rc::clone(&configuration);
        api.set(
            "get",
            self.lua.create_function(move |lua, ()| {
                let settings = reader.borrow();
                let result = lua.create_table()?;
                let editor_settings = lua.create_table()?;
                editor_settings.set("line_numbers", settings.settings().editor.line_numbers)?;
                result.set("editor", editor_settings)?;
                Ok(result)
            })?,
        )?;
        api.set(
            "save",
            self.lua.create_function(move |_, settings: mlua::Table| {
                let editor: mlua::Table = settings.get("editor")?;
                let mlua::Value::Boolean(line_numbers) = editor.get("line_numbers")? else {
                    return Err(mlua::Error::external(
                        "editor.line_numbers must be a boolean",
                    ));
                };
                let settings = Settings {
                    editor: EditorSettings { line_numbers },
                };
                configuration
                    .borrow_mut()
                    .save(settings)
                    .map_err(mlua::Error::external)
            })?,
        )?;
        editor.set("config", api)
    }
}
