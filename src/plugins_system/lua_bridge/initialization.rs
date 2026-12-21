//! Install host bindings and embedded Lua controls before evaluating user plugin scripts.

use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use super::LuaBridge;
use crate::command_system::CommandSystem;
use crate::contracts::UiNodeId;

impl LuaBridge {
    pub(crate) fn new(
        arguments: Rc<crate::application_arguments::ApplicationArguments>,
        first_id: UiNodeId,
        command_system: Rc<RefCell<CommandSystem>>,
        configuration: Rc<RefCell<crate::configuration::Configuration>>,
        preferences: Rc<RefCell<crate::plugin_preferences::PluginPreferences>>,
        catalog: Rc<RefCell<crate::plugins_system::PluginCatalog>>,
    ) -> mlua::Result<Self> {
        let bridge = Self {
            execution_budget: Rc::new(super::c_lua_execution_budget::LuaExecutionBudget::default()),
            input_handlers: Rc::new(RefCell::new(HashMap::new())),
            document_api: Rc::new(RefCell::new(
                super::c_document_api_state::DocumentApiState::default(),
            )),
            editor_state_handlers: Rc::new(RefCell::new(HashMap::new())),
            generated_text_requests: Rc::new(RefCell::new(Vec::new())),
            pointer_handlers: Rc::new(RefCell::new(HashMap::new())),
            layout_handlers: Rc::new(RefCell::new(HashMap::new())),
            document_state_handlers: Rc::new(RefCell::new(HashMap::new())),
            document_requests: Rc::new(RefCell::new(Vec::new())),
            document_callbacks: Rc::new(RefCell::new(HashMap::new())),
            command_system,
            lua: mlua::Lua::new(),
            commands: Rc::new(RefCell::new(Vec::new())),
            timers: Rc::new(RefCell::new(Vec::new())),
            started_at: Instant::now(),
            next_id: Rc::new(Cell::new(first_id.0)),
            current_parent: Rc::new(Cell::new(None)),
            action_handlers: Rc::new(RefCell::new(HashMap::new())),
        };

        bridge.execution_budget.install(&bridge.lua)?;
        let editor = bridge.lua.create_table()?;
        bridge.register_application_api(&editor, arguments)?;
        bridge.register_configuration_api(&editor, configuration)?;
        bridge.register_preferences_api(&editor, Rc::clone(&preferences))?;
        bridge.register_plugins_api(&editor, catalog, preferences)?;
        bridge.register_text_api(&editor)?;
        bridge.register_text_input_api(&editor)?;
        bridge.register_layout_api(&editor)?;
        bridge.register_pointer_api(&editor)?;
        bridge.register_button_api(&editor)?;
        bridge
            .lua
            .load(include_str!("../../../lua/ui/checkbox.lua"))
            .set_name("editor.checkbox")
            .call::<()>(editor.clone())?;
        bridge.register_container_api(&editor)?;
        bridge
            .lua
            .load(include_str!("../../../lua/ui/tabs.lua"))
            .set_name("editor.tabs")
            .call::<()>(editor.clone())?;
        bridge.register_editor_api(&editor)?;
        bridge.register_generated_text_api(&editor)?;
        bridge.register_scrollbar_api(&editor)?;
        bridge.register_popup_api(&editor)?;
        bridge.register_window_api(&editor)?;
        bridge.register_timer_api(&editor)?;
        bridge.register_file_api(&editor)?;
        bridge.register_command_api(&editor)?;
        bridge.register_document_api(&editor)?;
        bridge.register_document_access_api(&editor)?;
        bridge.register_search_api(&editor)?;
        bridge.register_replacement_api(&editor)?;
        bridge.register_editor_state_api(&editor)?;
        bridge.register_editor_input_api(&editor)?;
        bridge
            .lua
            .load(include_str!("../../../lua/ui/status_bar.lua"))
            .set_name("editor.status_bar")
            .call::<()>(editor.clone())?;
        bridge.lua.globals().set("editor", editor)?;

        Ok(bridge)
    }

    pub(crate) fn execute_plugin(
        &self,
        source: &str,
        name: &str,
        validate_ui: &mut impl FnMut(&[crate::contracts::UiCommand]) -> std::io::Result<()>,
    ) -> mlua::Result<()> {
        let checkpoint =
            super::c_lua_environment_checkpoint::LuaEnvironmentCheckpoint::capture(&self.lua)?;
        let command_start = self.commands.borrow().len();
        let result = super::c_lua_callback_state::LuaCallbackState::new(self).run_startup(|| {
            self.execution_budget.check(
                self.lua
                    .load(source.strip_prefix('\u{feff}').unwrap_or(source))
                    .set_name(name)
                    .exec(),
            )?;
            validate_ui(&self.commands.borrow()[command_start..]).map_err(mlua::Error::external)
        });
        if result.is_err() {
            checkpoint.restore()?;
        }
        result
    }
}
