use std::collections::HashSet;

type TableContents = Vec<(mlua::Value, mlua::Value)>;

/// Restores registrations and module-cache entries after a failed plugin load.
/// Arbitrary mutations inside previously shared nested tables are outside this checkpoint.
pub(super) struct LuaEnvironmentCheckpoint {
    tables: Vec<(mlua::Table, TableContents)>,
}
impl LuaEnvironmentCheckpoint {
    pub fn capture(lua: &mlua::Lua) -> mlua::Result<Self> {
        let globals = lua.globals();
        let editor: mlua::Table = globals.get("editor")?;
        let package: mlua::Table = globals.get("package")?;
        let mut candidates = vec![globals.clone(), editor.clone(), package.get("loaded")?];
        for table in [&globals, &editor] {
            for pair in table.pairs::<mlua::Value, mlua::Value>() {
                if let (_, mlua::Value::Table(value)) = pair? {
                    candidates.push(value);
                }
            }
        }
        candidates.push(lua.named_registry_value("notepad.plugin_exports")?);
        candidates.push(lua.named_registry_value("notepad.plugin_settings")?);
        let mut seen = HashSet::new();
        let mut tables = Vec::new();
        for table in candidates {
            if seen.insert(table.to_pointer()) {
                let contents = table.pairs().collect::<mlua::Result<TableContents>>()?;
                tables.push((table, contents));
            }
        }
        Ok(Self { tables })
    }
    pub fn restore(self) -> mlua::Result<()> {
        for (table, contents) in self.tables {
            table.clear()?;
            for (key, value) in contents {
                table.raw_set(key, value)?;
            }
        }
        Ok(())
    }
}
