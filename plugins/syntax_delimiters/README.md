# Syntax Delimiters plugin

## Purpose and dependencies

Color matching `{}` and `()` pairs using a configurable repeating palette. Load after
`default`, preferably after `syntax`. The installed `syntax` folder is required because
this plugin imports its language/scanner modules even when the syntax entry is disabled.

Colors follow opening-delimiter encounter order, not nesting depth. Matching closing
characters use their opener's color; the palette wraps. Strings/comments/property spans
are skipped. Mismatched closing delimiters are not forced into a false pair. Square
brackets and semantic matching across preprocessor conditions are not implemented.

## Modules

| Module | Responsibility |
| --- | --- |
| `plugin.lua` | Create and export the controller |
| `controller.lua` | Own document snapshots, reuse optional syntax analysis, refresh decorations and status |
| `matcher.lua` | Pair delimiters while respecting ignored token spans |
| `palette.lua` | Parse/serialize/validate RGB colors |
| `preferences.lua` | Resolve defaults and stored overrides, cache parsed values |
| `settings.lua` | Paginated color rows, inline text editing, previews, add/remove/reset |

## Data flow

Document events mark state dirty. The controller reuses a compatible `syntax` analysis
or asynchronously reads and scans a snapshot. It emits an owner-bound decoration layer
for that exact version. A 200 ms refresh loop observes palette/language changes. Queued
work checks stopped state and document identity before applying results.

## Settings

The manifest declares `palette`, a scalar comma-separated string of `#RRGGBB` colors.
The custom Settings window edits it as individual color rows with previews rather than
requiring manual string editing. Changes apply immediately. Reset removes the override.
An invalid saved palette uses defaults and marks the status button with `{!}` so the
user can open settings and repair it. At least one valid color is required.

## Export and teardown

```lua
local delimiters = editor.plugins.require("syntax_delimiters")
delimiters.refresh()
-- Explicit feature shutdown, if implementing a custom host:
-- delimiters.destroy()
```

Destroy stops recurring work, unregisters the settings factory, closes custom settings,
removes the owner/status item, and releases its document subscriptions/decorations.
It does not add general plugin hot-unloading support.
