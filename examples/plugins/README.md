# Installable plugin examples

[Plugin manual](../../docs/plugins/README.md)

Copy **one complete folder** below into your application's `plugins` directory, keeping
its name. Enable it in Settings → Plugins after `default`, then restart. Examples are
not loaded directly from this directory and are not enabled by the release template.

| Folder | Teaches |
| --- | --- |
| [hello](hello/plugin.lua) | Manifest, local module, parent IDs, Text/Button, style and updates |
| [clock](clock/plugin.lua) | Default host, generated editor, recurring timer, tab lifetime |
| [document_tools](document_tools/plugin.lua) | Active state, versioned read/search/selection/replace, decorations |
| [forms](forms/plugin.lua) | Windows, tabs, form fields, checkbox, preferences and validation |
| [bad_apple](bad_apple/README.md) | Animation, generated output, media resources, provider APIs |
| [commands](commands/plugin.lua) | Named commands, key binding, popup, status contribution |

All examples use the public Lua API only. Their entry scripts are loaded in automated
tests. The [API reference](../../docs/plugins/api/README.md) contains additional call
examples for every function, including low-level and optional-provider APIs.

Commands use the `example_commands.*` namespace; the example preference prefix is
`forms.*`. Remove those overrides through the settings UI if no longer wanted.
