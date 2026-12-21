# Document file workflows

`DocumentFiles` owns saved-file bindings, saved-text snapshots, state caching, and native
file-dialog service access. Workspace owns buffers; editor controls own per-view caret state.
The saved snapshot has named path/text fields and is compared with current text for dirty state.

Inspect/New/Open/Save/Close requests validate view/document/version identity. The Lua workflow
composes confirmation windows and retries with user decisions; this service performs validated
I/O and rebinding. Exit inspects every ordinary Workspace document, validates confirmed versions,
and proceeds only after required saves. Generated buffers are excluded from save prompts.

Open reads UTF-8, creates/binds a new buffer only after success, and closes the old buffer only
when no view references it. Save updates path/saved text/cache only after a successful write.
Native dialog cancellation is distinct from graphical unavailability; only unavailability uses
the terminal path-entry workflow. Manual paths refuse replacing an existing file without an
overwrite-confirmation mechanism. Low-level UI removal does not perform document save checks.

See the [user workflow](../../docs/users/editing.md) and [Lua contract](../../docs/plugins/documents.md).
