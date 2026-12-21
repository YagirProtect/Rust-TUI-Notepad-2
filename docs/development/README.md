# Developer guide

[Handbook](../README.md) · [Architecture](../../ARCHITECTURE.md) · [Code style](code-style.md)

This track describes the editor implementation. The [plugin manual](../plugins/README.md)
is intentionally separate and teaches only public Lua behavior.

## Source map

| Directory | Owns |
| --- | --- |
| `src/core` | Documents, edit validation/transactions, inverse history, views and selections |
| `src/contracts` | UI commands/events and prepared snapshots, independent of terminal widgets |
| `src/editor_controls` | View-to-node bindings, focus, editing input, scroll, and decorations |
| `src/tui` | Terminal session/input, tree, layout, rendering, generic pointer/modal interaction |
| `src/plugins_system` | Catalog/load order, interpreter, bindings, callbacks, and queued requests |
| `lua/ui` | Host-provided reusable Lua controls and workflows |
| `plugins` | Shipped interface/features written against the public API |
| `src/document_files` | New/Open/Save/Close/Exit state validation and saved-text binding |
| `src/file_system` | Portable paths, file I/O, JSON preservation/recovery |
| `src/configuration`, `src/plugin_preferences` | Typed editor schema versus flat scalar plugin values |
| `src/application_arguments` | Immutable native startup input and resolved document paths |
| `src/command_system` | Named handlers, bindings, queue and dispatch |
| `src/platform`, `src/clipboard` | OS dialogs, launching, key-layout fallback, clipboard |
| `src/app` | Composition root, frame/event scheduling, delivery between owners |

## First code paths to read

1. `main.rs` captures arguments and initializes logging/application lifetime.
2. `app/initialization.rs` creates services and validates initial plugin UI.
3. `plugins_system/loading.rs` loads enabled plugins in order with failure isolation.
4. `app/run_loop.rs` routes terminal events using the last rendered frame's geometry.
5. `app/plugin_updates.rs` delivers queued native requests, callbacks, and UI changes.
6. `core/document/c_document.rs` validates/apply/rolls back edits and records inverses.

Ordinary event-loop execution is single-threaded. Deferred callbacks avoid retaining
workspace/renderer borrows across Lua execution. The document-change channel queues
notifications for all bound views before subsequent input.

## Maintenance tasks

- [Testing, API coverage, and examples](testing.md)
- [Style and responsibility rules](code-style.md)
- [Release checklist and packaging](release.md)
- [Current architecture and lifetime invariants](../../ARCHITECTURE.md)

Changes to a public Lua function require implementation, annotated declarations, examples,
tests, and regeneration of the plugin reference. Changes to an internal type do not
belong in plugin-facing documentation unless observable behavior changes.
