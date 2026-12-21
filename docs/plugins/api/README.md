# Plugin API reference

[Plugin manual](../README.md)

## Complete catalogs

- [Every function, signature, parameter, return, and call example](reference.md)
- [Every declared object, option type, field, and alias](types.md)

These pages describe the public Lua surface. They do not expose implementation classes,
terminal-library widgets, or internal queues. Use the IDE declarations for completion;
use this reference for lookup and the manual for complete workflows.

## Choose an area

| Area | Public entry points | Walkthrough |
| --- | --- | --- |
| Text and containers | `create_text`, `row`, `column`, `masked_row`, setters, measurements | [UI](../ui.md) |
| Interactive controls | `create_button`, `checkbox`, `text_input`, `on_pointer` | [UI](../ui.md) |
| Overlays | `popup`, `dialog`, `window`, `message_box`, `input_box` | [UI](../ui.md) |
| Tabs and status | `tabs`, `document_tabs`, `status_bar` and returned controller methods | [Interop](../interop.md) |
| Editors and buffers | `create_editor`, generated editors, line numbers, scrollbars | [Documents](../documents.md) |
| State and analysis | `on_editor_state`, `on_document_state`, `documents.watch/read`, decorations | [Documents](../documents.md) |
| Find, replace, selection | `documents.find/replace`, `set_selection`, `word_range`, search windows | [Documents](../documents.md) |
| Typing hooks | `on_editor_input` | [Documents](../documents.md) |
| File workflows | New/Open/Save/Save As/Close, `request_exit`, low-level requests | [Documents](../documents.md) |
| Commands and keys | Register/unregister, bind/unbind, run | [Commands](../commands.md) |
| Configuration | `editor.config`, `editor.prefs`, plugin settings/catalog | [Settings](../settings.md) |
| Providers | `editor.plugins.export/require`, default/syntax APIs | [Interop](../interop.md) |
| Lifetime and scheduling | `after`, `now_ms`, remove, owner subscriptions | [Lifetime](../lifecycle.md) |
| Startup and OS | `editor.app`, `open_file` | [Application](../application.md) |

## Shared rules

Offsets use Unicode scalar positions including LF, ranges are half-open, displayed
line/column values start at one, layout uses terminal cells, and Lua arrays/order indexes
start at one. IDs are opaque and their kinds are not interchangeable. See
[concepts](../concepts.md) before using versioned requests.

Plain functions use `.`, object methods shown with `:` require their receiver. In
particular, the document-tab controller's functions use `.`, while generic Tabs and
status/field objects use `:`. Optional providers must be loaded before requiring them.
The reference is a pre-release contract, not a promise of permanent API compatibility.
