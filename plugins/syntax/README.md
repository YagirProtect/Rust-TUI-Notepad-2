# Syntax Highlighting plugin

## Purpose and requirements

Load after `default`. The plugin automatically detects a new document's language from
its extension and adds a language button to the shared status bar. Choose a language
manually or return to Auto Detect. Unsupported extensions use Plain Text.

Supported IDs: `rs`, `cs`, `yaml`, `ini`, `lua`, `js`, `html`, `toml`, `json`, `c`, `php`,
and `text`. These are language-definition IDs, not a complete ecosystem of file aliases.

## Modules

| Module | Responsibility |
| --- | --- |
| `plugin.lua` | Create the controller and export `syntax` |
| `controller.lua` | Track documents/versions, queue analysis, update language UI, connect input transformations |
| `highlighter.lua` | Scan text into lexical spans |
| `editing.lua` | Paired typing, indentation/newline assistance, and blank-indentation Backspace |
| `palette.lua` | Token colors |
| `languages/init.lua` | Load definitions and extension lookup |
| `languages/<id>.lua` | Language-specific words, comments, strings, and related rules |

## Analysis and update flow

Document events create/update per-document state. A queued document read captures text
and version. Analysis is applied only when identity/version/language still match; stale
results are discarded or refreshed. An owner-bound decoration layer changes color without
editing text or Undo. Active-editor state updates the status caption.

The input hook reuses current lexical analysis when available. It can return paired
characters and resulting selection, preserve indentation, align a closing brace, or
remove blank indentation in one edit. Returning nil uses ordinary typing behavior.

C# rules include muted-yellow interface-style identifiers beginning with capital `I`,
selected Unity/.NET class names in green, and distinct preprocessor/region coloring.
These are lexical heuristics, not compiler type resolution.

## Public API

```lua
local syntax = editor.plugins.require("syntax")
syntax.set_language(document_id, "cs")
local language, manual = syntax.get_language(document_id)
local analysis = syntax.get_analysis(document_id)
```

`auto` restores extension detection. `get_analysis` returns nil unless its snapshot matches
current version and language. Returned text/spans are shared **read-only**. The delimiter
plugin can reuse them. See [reference](../../docs/plugins/api/README.md).

## Limitations and extension

This is a lightweight scanner, not an LSP, compiler, formatter, or semantic highlighter.
There are no completions, diagnostics, project symbols, or arbitrary formatting guarantees.
Definitions and palette are source modules, not a theme/preferences UI. Add a language
module, register its ID in `languages/init.lua`, and add scanner/input tests before shipping.
