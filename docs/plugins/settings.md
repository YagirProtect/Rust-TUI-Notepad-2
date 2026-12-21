# Settings and preferences

[Plugin manual](README.md)

## Plugin preferences

`editor.prefs` stores scalar values using literal flat keys. Use your folder as a prefix:

```lua
local format = editor.prefs.get("clock.format", "%H:%M:%S")
editor.prefs.set("clock.format", "%H:%M")
local customized = editor.prefs.has("clock.format")
editor.prefs.delete("clock.format")
```

Values can be strings, booleans, integers, or finite numbers. Tables, nil, functions,
NaN, and infinities are rejected. `get` does not populate the file. `set`/`delete` persist
immediately; handle write failures. A dot in a key does not create nested JSON.

Declare defaults in `data.json`:

```json
{ "name": "Clock", "version": "0.1.0", "description": "Clock example",
  "settings": { "format": "%H:%M:%S", "enabled": true } }
```

The generic plugin-settings UI compares stored values with these defaults. Editing all
defaults does not write them until a change is saved. Returning a setting to its default
removes the override. A setting not declared by the manifest is still editable if saved.

`editor.plugins.settings(folder, include_defaults)` returns settings and their defaults/
kinds. Use `set_setting`/`reset_setting` to preserve namespacing and declared-type checks.
These differ from raw `prefs.set`, which does not validate a manifest's declared type.

## Custom settings UI

```lua
editor.plugins.register_settings("clock", function(plugin)
    return editor.window({ title = plugin.name .. " — Settings", width = 48 }, function()
        editor.checkbox({ text = "Enabled", checked = editor.prefs.get("clock.enabled", true) },
            function(checked)
                editor.prefs.set("clock.enabled", checked)
            end)
    end)
end)
```

The factory must return a window ID. It is used both by the plugin list and
`editor.plugin_settings(plugin)`. Passing nil unregisters it and restores the standard
settings editor. A disabled plugin can still have its saved values edited through the
generic editor, but its custom factory is unavailable until loaded.

## Editor settings and activation

`editor.config.get()` returns a copy of application settings. Currently the schema is
`{ editor = { line_numbers = boolean } }`. `config.save(settings)` persists this typed
schema; it is not an arbitrary plugin key/value store. The default Settings UI also
updates its document controls after saving; saving config alone does not promise that
every existing custom control is reconfigured automatically.

`plugins.list`, `set_enabled`, and `move` expose the plugin catalog and next-start order.
Moving/toggling does not unload or rerun a plugin. Do not implement a fake hot-reload
button by changing only the checkbox; a real restart is required.
