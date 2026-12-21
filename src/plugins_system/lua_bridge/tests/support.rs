use super::super::LuaBridge;
use crate::contracts::{UiCommand, UiNodeId};
use std::time::Instant;

pub(crate) fn bridge_from_script(
    source: &str,
    name: &str,
    first_id: UiNodeId,
) -> mlua::Result<LuaBridge> {
    let bridge = new_bridge(
        first_id,
        crate::command_system::tests::support::command_system(),
    )?;
    bridge.execute_script(source, name)?;
    Ok(bridge)
}

pub(crate) fn new_bridge(
    first_id: UiNodeId,
    commands: std::rc::Rc<std::cell::RefCell<crate::command_system::CommandSystem>>,
) -> mlua::Result<LuaBridge> {
    let fixture = crate::configuration::tests::support::TestConfiguration::new();
    let bridge = LuaBridge::new(
        std::rc::Rc::new(crate::application_arguments::ApplicationArguments::default()),
        first_id,
        commands,
        fixture.store.clone(),
        fixture.preferences.clone(),
        fixture.catalog.clone(),
    )?;
    // The test directory lives for exactly as long as the interpreter.
    bridge.configure_modules(
        crate::file_system::c_file_system::FileSystem::new(Some(std::path::PathBuf::from(env!(
            "CARGO_MANIFEST_DIR"
        ))))
        .map_err(mlua::Error::external)?,
    )?;
    bridge.lua.set_app_data(fixture);
    Ok(bridge)
}

pub(crate) fn plugin_catalog(
    bridge: &LuaBridge,
) -> std::rc::Rc<std::cell::RefCell<crate::plugins_system::PluginCatalog>> {
    bridge
        .lua
        .app_data_ref::<crate::configuration::tests::support::TestConfiguration>()
        .unwrap()
        .catalog
        .clone()
}

pub(crate) fn run_script(
    source: &str,
    name: &str,
    first_id: UiNodeId,
) -> mlua::Result<Vec<UiCommand>> {
    Ok(bridge_from_script(source, name, first_id)?.take_commands())
}

pub(crate) fn next_deadline(bridge: &LuaBridge) -> Instant {
    bridge
        .timers
        .borrow()
        .iter()
        .map(|timer| timer.deadline)
        .min()
        .expect("expected a scheduled timer")
}

pub(crate) fn weak_lua(bridge: &LuaBridge) -> mlua::WeakLua {
    bridge.lua.weak()
}

impl LuaBridge {
    pub(crate) fn execute_script(&self, source: &str, name: &str) -> mlua::Result<()> {
        super::super::c_lua_callback_state::LuaCallbackState::new(self).run_startup(|| {
            self.lua
                .load(source.strip_prefix('\u{feff}').unwrap_or(source))
                .set_name(name)
                .exec()
        })
    }
}
