# Host-provided Lua UI components

These modules implement reusable public controls and workflows, separate from installed feature
plugins. They are loaded by the host; plugin authors call the `editor` API rather than requiring
this directory or coupling to its module initialization signatures.

| Module | Responsibility |
| --- | --- |
| `checkbox.lua`, `text_input.lua` | Checkbox and form-field controller state |
| `tabs.lua`, `status_bar.lua` | Generic composition and controller lifetimes |
| `window.lua`, `message_box.lua`, `input_box.lua` | Framing and modal result workflows |
| `document_workflow.lua`, `document_tabs.lua` | Save decisions and document-tab policy |
| `find_dialog.lua` | Find/Replace window state and versioned search/replacement |
| `generated_editor.lua` | Read-only output wrapper and completion handling |
| `plugin_list.lua`, `plugin_settings.lua` | Catalog/order UI and default/custom setting editors |

Public behavior belongs in the [plugin manual](../../docs/plugins/README.md). Internal changes
must preserve event ordering, programmatic-close versus cancellation behavior, and owner cleanup.
