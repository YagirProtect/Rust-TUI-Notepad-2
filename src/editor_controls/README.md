# Editor controls

`EditorControls` binds UI node IDs to `EditorControl` instances containing core EditorViews,
scroll state, and presentation flags. Workspace owns documents; UiTree owns node membership.
This service neither owns those services nor registers commands.

- `synchronization.rs`: reconcile live nodes/bindings and one subscription per document.
- `keyboard.rs`, `commands.rs`, `input_hooks.rs`: input, clipboard/history operations, transforms.
- `mouse.rs`, `selection_requests.rs`: focus, drag/double-click selection, validated requests.
- `scrolling.rs`, `snapshots.rs`: extents, viewport movement, terminal-cell presentation.
- `decorations.rs`: owner/version-scoped layers projected into visible snapshots.
- `generated_text.rs`, `replacements.rs`: validated deferred edits and generated output.

All views consume document-change notifications before subsequent input. Ordinary documents
are closed by file workflows when unreferenced; the last generated view releases its generated
buffer. Shutdown unsubscribes while Workspace still exists. Owner removal releases stale
requests/decorations, and versions prevent applying snapshot offsets to unrelated text.

Scalar positions, grapheme rendering, tab expansion, and cell coordinates are distinct.
Conversion occurs at presentation/input boundaries, not by changing the core position unit.
See [architecture](../../ARCHITECTURE.md).
