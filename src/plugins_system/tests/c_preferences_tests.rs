use crate::{contracts::UiNodeId, plugins_system::lua_bridge::tests::support::bridge_from_script};

#[test]
fn lua_preferences_support_scalar_values_defaults_existence_and_deletion() {
    bridge_from_script(
        r#"
        assert(editor.prefs.get('missing') == nil)
        assert(editor.prefs.get('missing', false) == false)
        assert(editor.prefs.get('missing', 'default') == 'default')
        assert(not editor.prefs.has('clock.format'))
        editor.prefs.set('clock.format', '%H:%M')
        editor.prefs.set('clock.enabled', false)
        editor.prefs.set('clock.interval', 1000)
        editor.prefs.set('clock.scale', 1.5)
        assert(editor.prefs.get('clock.format') == '%H:%M')
        assert(editor.prefs.get('clock.enabled', true) == false)
        assert(editor.prefs.get('clock.interval') == 1000)
        assert(math.type(editor.prefs.get('clock.interval')) == 'integer')
        assert(editor.prefs.get('clock.scale') == 1.5)
        assert(editor.prefs.has('clock.format'))
        assert(editor.prefs.delete('clock.format'))
        assert(not editor.prefs.delete('clock.format'))
        assert(not editor.prefs.has('clock.format'))
    "#,
        "prefs.lua",
        UiNodeId(1),
    )
    .unwrap();
}

#[test]
fn unsupported_lua_values_do_not_replace_a_saved_preference() {
    bridge_from_script(
        r#"
        editor.prefs.set('plugin.key', 'Keep')
        for _, value in ipairs({{}, function() end, 0/0, math.huge}) do
            local ok = pcall(editor.prefs.set, 'plugin.key', value)
            assert(not ok)
            assert(editor.prefs.get('plugin.key') == 'Keep')
        end
        assert(not pcall(editor.prefs.set, 'plugin.key', nil))
        assert(editor.prefs.get('plugin.key') == 'Keep')
    "#,
        "invalid_prefs.lua",
        UiNodeId(1),
    )
    .unwrap();
}

#[test]
fn typed_configuration_uses_snapshots_and_is_independent_from_plugin_preferences() {
    bridge_from_script(
        r#"
        local settings = editor.config.get()
        assert(settings.editor.line_numbers == false)
        settings.editor.line_numbers = true
        assert(editor.config.get().editor.line_numbers == false)
        editor.config.save(settings)
        assert(editor.config.get().editor.line_numbers == true)
        editor.prefs.set('editor.line_numbers', 'Independent preference')
        assert(editor.config.get().editor.line_numbers == true)
        assert(editor.prefs.get('editor.line_numbers') == 'Independent preference')
        local ok = pcall(editor.config.save, {editor={line_numbers='wrong type'}})
        assert(not ok)
        assert(editor.config.get().editor.line_numbers == true)
    "#,
        "typed_config.lua",
        UiNodeId(1),
    )
    .unwrap();
}
