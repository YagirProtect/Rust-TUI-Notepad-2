# Architecture

## Ownership

`App` is the composition root. It creates services, coordinates updates, and owns the
terminal loop. It does not implement document editing, editor selection rules, file
workflows, or Lua widgets.

```mermaid
flowchart TD
    App --> Workspace
    Workspace --> Document["Document: text, transactions, history, version, change event"]
    App --> EditorControls
    EditorControls --> EditorControl["EditorControl per UI node"]
    EditorControl --> EditorView
    EditorView --> Selection
    App --> UiTree
    App --> PluginsSystem
    PluginsSystem --> LuaBridge
    LuaBridge --> Lua["Lua state, handlers, timers, request queues"]
    App --> DocumentFiles
    App --> CommandSystem
```

An Editor UI node stores a document ID. Its `EditorView` belongs to `EditorControls`,
not to the node or the document. Multiple views can reference the same document while
keeping independent selections and scroll positions.

## Responsibilities

| Area | Responsibility |
| --- | --- |
| `core` | Text, transactions, Undo/Redo, versions, selections, and cursor operations. Depends only on core types, generic events, and libraries. |
| `events` | Generic synchronous subscription and notification mechanism. |
| `text` | Shared Unicode text operations independent of documents and terminal rendering. |
| `contracts` | UI commands, events, snapshots, geometry, colors, and neutral key representations. |
| `editor_controls` | Binds UI editor nodes to core views; handles focus, mouse selection, scrolling, decorations, and validated edit requests. |
| `command_system` | Command registration, key bindings, dispatch, queued invocations, and default editor command setup. |
| `document_files` | New/Open/Save/Close/Exit workflows, saved-text snapshots, document paths, confirmation checks, and view rebinding. |
| `file_system` | Application paths and filesystem operations. Does not own documents, dialogs, or the plugin lifecycle. |
| `configuration` | Typed editor settings in `editor.config`. |
| `plugin_preferences` | Scalar plugin preferences in `plugin_prefs.json`, independent of the editor settings schema. |
| `platform` / `clipboard` | Native dialogs, associated-file launching, keyboard-layout mapping, and the system clipboard. |
| `plugins_system` | Plugin metadata, load order, module loading, Lua API bindings, and callback/request lifetime management. |
| `tui` | Terminal session, input decoding, UI tree, layout, rendering, and generic control interaction. Rendering uses prepared editor snapshots. |
| `app` | Composition, request delivery, frame scheduling, and terminal event routing. |
| `application_arguments` | Immutable native startup arguments, launch directory, executable path, and resolved document paths. Lua closures retain the shared service; plugins receive fresh snapshots. |

`command_system` invokes editor operations through its execution context. Editor
controls do not register commands or depend on the registry. The TUI uses key types
from `contracts`, so input normalization does not depend on command execution.

`UiLayoutEngine` resolves scrollbar visibility across passes. Its private `LayoutPass`
measures and places a single immutable tree snapshot. `UiTree` alone mutates node
membership and parent/child relationships.

## Updates and lifetimes

1. Lua callbacks queue UI commands and native requests. They do not borrow the live
   workspace or renderer.
2. `app/plugin_updates.rs` applies queued UI changes and delivers requests to their
   owning services. Search, selection, and replacement requests validate document
   identity/version before changing view or document state.
3. Successful document transactions update history and version, then emit a change
   event. `EditorControls` processes notifications for every matching view before
   subsequent input.
4. The application publishes document/editor snapshots to Lua. Layout and rendering
   use the resulting tree and prepared control snapshots.

The terminal event loop uses the geometry of the last rendered frame for hit-testing.
It delivers modal cancellation callbacks before releasing removed controls' handlers.

UI-owned subscriptions, actions, decoration layers, and pending document callbacks
are released when their owning nodes are removed. A single document subscription is
shared by its editor controls and removed when no controls need it. Removing the last
generated view closes its generated document. File workflows close ordinary documents
only when no UI views reference them.

Lua callback checkpoints roll back queued effects, newly registered handlers, and
command registry changes when a callback fails. They do not undo arbitrary changes to
Lua tables or native operations that have already completed. Timers belong to the
interpreter; window-specific timer callbacks must check the window's lifetime.

## Lua composition

`lua/ui` provides reusable widgets and workflows built from the public `editor` API.
Plugins own their interface and feature policy:

- `default/plugin.lua`: application commands, editor composition, status, and exports.
- `default/menus.lua`: menu definitions and shared menu construction.
- `default/settings.lua`: the Settings window and its selection state.
- `syntax`: language definitions, analysis, highlighting, and typing transformations.
- `syntax_delimiters`: delimiter matching, palette preferences, and palette UI.

Plugins use standard `require` for modules and `editor.plugins.export/require` for
explicit APIs shared with plugins loaded later. Enabling, disabling, or reordering
plugins takes effect after restart.

Plugin startup failures are isolated. The catalog records each error and continues
with the remaining plugins. Startup checkpoints restore top-level globals, public
API tables, module-cache entries, exports, and settings registrations, in addition
to queued effects and command registrations. They do not restore arbitrary nested
tables shared by earlier plugins or native operations that already completed.
Initial UI commands are validated as a batch before being accepted.

Lua execution is checked every 1,000 instructions. Startup has a shared budget of
2 seconds or 100 million instructions; each callback has 500 milliseconds or
25 million instructions. Nested callbacks inherit the active budget. Exceeding
either limit raises a Lua error and rolls back queued effects. The hook cannot
interrupt blocking native calls or OS operations; this is not a security sandbox.

Invalid typed settings in `editor.config`, `plugin_prefs.json`, and `plugins/init.json`
are preserved beside the original as `.invalid.<pid>-<counter>.bak` before defaults
are written. If preservation or writing fails, the original remains and startup uses
in-memory defaults. Missing or invalid plugin initialization enables only a valid
installed `default` plugin. Other discovered plugins remain disabled.

Logging first tries the usual executable-relative log, then a process-specific file
under the temporary directory. If both are unavailable, startup prints the diagnostic
before entering the terminal screen and continues without file logging.

## Invariants and checks

Runtime `expect` calls describe internal invariants: validated tree links, traversal of
existing nodes under an immutable borrow, and reversing edits generated by the same
document. Invalid external UI commands and stale plugin requests return errors or are
rejected before mutation. Tests intentionally use assertions and `unwrap` to report
failures immediately.

Rust uses `cargo fmt`. Lua uses StyLua with `.stylua.toml`; the formatter is development
tooling, not an application dependency.

Rust API conventions follow the general
[Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html), with
the project's `c_`/`e_` file naming convention retained. Chromium-specific build,
directory, threading, and async restrictions do not apply to this Cargo application.

- Getters use `text()`, `version()`, `id()`, `anchor()`, and `head()` names.
- Edit application borrows actions; copies retained for events and history remain owned.
- `TransactionError` names the failed action index and exposes its edit error through
  `Error::source`. Edit and UI tree errors implement `Display` and `Error`; converting
  them to `io::Error` preserves the original type.
- Configuration recovery and plugin timer delivery have infallible APIs. Recoverable
  runtime plugin errors are logged without propagating them out of the event loop.
- Clipboard/history operations use named enum variants. Saved-file bindings and
  published editor state have named fields rather than positional tuple fields.
- Guard values and transactions are `#[must_use]`. Public fallible APIs document
  their failure modes; character-coordinate APIs document units and index origins.

Clippy checks unnecessary result wrappers, public error/panic documentation, and
missing `#[must_use]` annotations alongside its default checks.

```text
cargo fmt --all -- --check
stylua --check --verify lua lua_api plugins examples src/app/tests
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline --all-targets
cargo build --offline --bins
```

Tests use separate `tests` modules, mock native services, and Ratatui's test backend.
Native dialog, clipboard, terminal, and OS behavior still requires interactive checks
on each supported operating system.
