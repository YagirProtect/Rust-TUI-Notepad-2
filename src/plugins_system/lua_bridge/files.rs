use std::path::Path;

use super::LuaBridge;

impl LuaBridge {
    pub(super) fn register_file_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        editor.set(
            "open_file",
            self.lua.create_function(|_, path: String| {
                crate::platform::open_file(Path::new(&path)).map_err(mlua::Error::external)
            })?,
        )?;
        Ok(())
    }
}
