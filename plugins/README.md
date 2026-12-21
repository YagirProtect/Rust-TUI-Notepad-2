# Shipped plugins

The application discovers immediate subfolders of this directory. Each contains a
`data.json` manifest and `plugin.lua` entry. The activation file `init.json` is local
configuration; copy `init.example.json` on first checkout or use Settings > Plugins.

| Plugin | Purpose | Required order |
| --- | --- | --- |
| [default](default/README.md) | Main editor interface, menus, document tabs, status | First |
| [syntax](syntax/README.md) | Language selection, coloring, typing assistance | After default |
| [syntax_delimiters](syntax_delimiters/README.md) | Cycling colors for `{}` and `()` | After default; preferably after syntax |
| [error_demo](error_demo/README.md) | Deliberately triggered errors for diagnostics | After default; normally disabled |

The [Bad Apple example](../examples/plugins/bad_apple/README.md) and smaller
[plugin examples](../examples/plugins/README.md) are separate from installed features.
They are copied here only when a user wants to try them.

Plugin users: [settings guide](../docs/users/settings.md).
Plugin authors: [Lua-only manual](../docs/plugins/README.md),
[API](../docs/plugins/api/README.md), and [first plugin](../docs/plugins/quick-start.md).
Activation/order changes require restart. There is no automatic dependency solver.
