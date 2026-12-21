use super::LuaBridge;
use crate::file_system::c_file_system::FileSystem;
use std::path::PathBuf;

impl LuaBridge {
    pub(crate) fn configure_modules(&self, files: FileSystem) -> mlua::Result<()> {
        let root = std::path::absolute(files.plugins_path()).map_err(mlua::Error::external)?;
        let resources = root
            .parent()
            .ok_or_else(|| mlua::Error::external("Application root is missing"))?
            .to_path_buf();
        let editor: mlua::Table = self.lua.globals().get("editor")?;
        let app: mlua::Table = editor.get("app")?;
        app.set(
            "resource_path",
            self.lua.create_function(move |lua, relative: String| {
                let path = resources.join(relative);
                lua.create_string(path.as_os_str().as_encoded_bytes())
            })?,
        )?;
        let package: mlua::Table = self.lua.globals().get("package")?;
        let searchers: mlua::Table = package.get("searchers")?;
        // Preserve standard require and its cache. Rust reads module files so Unicode
        // paths behave consistently on Windows, Linux, and macOS.
        let loader = self.lua.create_function(move |lua, name: String| {
            let parts: Vec<_> = name.split('.').collect();
            let valid = parts.iter().all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
            });
            if valid {
                let relative: PathBuf = parts.iter().collect();
                for path in [
                    root.join(&relative).with_extension("lua"),
                    root.join(&relative).join("init.lua"),
                ] {
                    match files.load_text(&path) {
                        Ok(source) => {
                            let function = lua
                                .load(source.strip_prefix('\u{feff}').unwrap_or(&source))
                                .set_name(format!("@{}", path.display()))
                                .into_function()?;
                            return Ok((
                                mlua::Value::Function(function),
                                mlua::Value::String(
                                    lua.create_string(path.to_string_lossy().as_ref())?,
                                ),
                            ));
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                        Err(error) => {
                            return Err(mlua::Error::external(format!(
                                "{}: {error}",
                                path.display()
                            )));
                        }
                    }
                }
            }
            Ok((
                mlua::Value::String(lua.create_string(format!(
                    "\n\tno plugin module '{name}' in {}",
                    root.display()
                ))?),
                mlua::Value::Nil,
            ))
        })?;
        for index in (2..=searchers.raw_len()).rev() {
            searchers.raw_set(index + 1, searchers.raw_get::<mlua::Value>(index)?)?;
        }
        searchers.raw_set(2, loader)
    }
}
