use super::LuaBridge;
use crate::application_arguments::ApplicationArguments;
use std::rc::Rc;

impl LuaBridge {
    pub(super) fn register_application_api(
        &self,
        editor: &mlua::Table,
        arguments: Rc<ApplicationArguments>,
    ) -> mlua::Result<()> {
        let api = self.lua.create_table()?;
        let raw = Rc::clone(&arguments);
        api.set(
            "arguments",
            self.lua.create_function(move |lua, ()| {
                lua.create_sequence_from(
                    raw.values
                        .iter()
                        .map(|value| lua.create_string(value.as_encoded_bytes()))
                        .collect::<mlua::Result<Vec<_>>>()?,
                )
            })?,
        )?;
        let files = Rc::clone(&arguments);
        api.set(
            "files",
            self.lua.create_function(move |lua, ()| {
                let paths = lua.create_table()?;
                let errors = lua.create_table()?;
                for path in &files.files {
                    if let Some(path) = path.to_str() {
                        paths.raw_push(path)?;
                    } else {
                        errors.raw_push(format!(
                            "Cannot open a path that is not valid UTF-8: {}",
                            path.display()
                        ))?;
                    }
                }
                Ok((paths, errors))
            })?,
        )?;
        api.set(
            "working_directory",
            self.lua
                .create_string(arguments.working_directory.as_os_str().as_encoded_bytes())?,
        )?;
        api.set(
            "executable",
            self.lua
                .create_string(arguments.executable.as_os_str().as_encoded_bytes())?,
        )?;
        editor.set("app", api)
    }
}
