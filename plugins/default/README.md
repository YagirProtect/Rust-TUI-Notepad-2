# Default editor plugin

## Purpose and installation

This plugin is the normal application interface. It is enabled in the release template
and should load before feature plugins. Disabling it removes the menus, document-tab
host, and exported status bar; it does not disable the underlying public UI API.

## Modules and responsibilities

| Module | Responsibility |
| --- | --- |
| `plugin.lua` | Compose the main interface, register application commands, open startup files, update status, publish the default API |
| `menus.lua` | File/Edit menu definitions and popup construction |
| `settings.lua` | Settings window, Editor/Plugins pages, line-number preference propagation |

Reusable tab, window, field, file-workflow, and status components are public editor APIs.
This plugin selects their placement and policy rather than redefining them.

## Startup and interaction flow

1. Create the central content host and menu row.
2. Create document tabs, using `editor.app.files()` for startup paths or one empty document.
3. Create a status bar and subscribe to active-editor state.
4. Register File/Edit/search/tab commands and keyboard bindings.
5. Publish the `default` API so later plugins can add hosted tabs and status items.

File/Open creates another document tab. Dirty titles show `*`. Save and Save As update
file binding after success. Closing a dirty tab or exiting asks Save / Don't Save / Cancel.
A failed/cancelled operation preserves the user's document. Closing the last document
creates an empty one. Tab drag/wheel/overflow and middle-click closure use the shared tab
control. Find/Replace provide multiline fields with F3/Shift+F3 navigation.

## Public exports

```lua
local host = editor.plugins.require("default")
local tab = host.create_tab({title = "Tools"}, function()
    editor.create_text("Feature-owned content")
end)
local label = host.status_bar:add_text({text = "Ready"})
```

`create_tab(options, body)` returns a hosted tab with `is_open`, `set_title`, `select`,
and `close`. A custom `on_close` can reject closing by returning false. Body runs once;
use retained IDs to update its content. Status items provide `set_text`, `set_style`, and
`remove`. See [interop](../../docs/plugins/interop.md).

## Configuration and limitations

The Editor page stores `editor.config.editor.line_numbers` and updates this plugin's
existing views. The Plugins page edits activation/order and delegates plugin-specific
settings. The default interface does not provide an OS default-association button.
No autosave, session restoration, encoding selection, external-file watching, or native
macOS Command-key map is implemented. See [user guide](../../docs/users/editing.md).
