# Documents, editing, and highlighting

[Plugin manual](README.md) · [Examples](../../examples/plugins/README.md)

## Observe the active editor

Create a long-lived UI owner, then subscribe. The callback receives an initial snapshot
on a later update and subsequent changes. Nil means there is no active editor.

```lua
local owner = editor.create_text("No document", { region = "bottom" })
local active
editor.on_editor_state(owner, function(state)
    active = state
    editor.set_text(owner, state and ("Line " .. state.line .. ", column " .. state.column)
        or "No document")
end)
```

State includes the view/document IDs, version, path, dirty/read-only flags, scalar
position, anchor, selection length, and line/column. Do not treat the active state as
an event for every document. Use `editor.documents.watch` to track all open documents.
Its events are `opened`, `changed`, `path_changed`, and `closed`; an initial subscription
reports existing documents as opened. Event delivery is queued, not inside your edits.

## Read versioned text

```lua
editor.documents.read(owner, active.document_id, function(snapshot, error)
    if not snapshot then
        return -- the document/owner may have gone away
    end
    local count = utf8.len(snapshot.text)
    editor.set_text(owner, "Snapshot has " .. count .. " characters")
end)
```

Reads return a complete LF-separated string and its document/version identity.
If doing delayed analysis, compare versions before using it. Removing the owner drops
pending callbacks; a callback that never arrives after destruction is expected.

## Find and select

```lua
local state = active
if state then
    editor.documents.find(owner, state.document_id, "TODO", true, function(result)
        if not result or not result.matches[1] then return end
        local match = result.matches[1]
        editor.set_selection({
            owner = owner, view = state.view, document_id = result.document_id,
            version = result.version, anchor = match.start, head = match["end"],
        })
    end)
end
```

Search is literal. Empty queries have no matches. Case-insensitive matching uses Unicode
lowercase comparison, not full case folding or regular expressions. Ranges use scalar
offsets and exclude the end position. Selection requests are ignored if the view,
document, owner, or version no longer matches. `word_range(text, position)` uses the
same word-selection policy as a double-click.

## Replace text

```lua
local state = active
if state then
    editor.documents.replace({
        owner = owner, view = state.view, document_id = state.document_id,
        version = state.version, query = "TODO", replacement = "DONE", match_case = true,
    }, function(result, error)
        if result then editor.set_text(owner, "Replaced " .. result.count) end
    end)
end
```

With a `range`, Replace validates and replaces one exact match. Without it, it replaces
all original literal matches in one Undo transaction. Inserted text is not searched
again. An empty replacement deletes matches. Stale versions, closed views/owners, and
read-only buffers are rejected before edits. Newline spellings are normalized to LF.
Use `find_dialog`/`replace_dialog` for the existing full window workflows.

## Decorations and typing assistance

`set_text_decorations(owner, document_id, version, spans)` replaces that owner's color
layer for a document. Spans contain `start`, `["end"]`, and `foreground`. Ranges must
be nonempty, nonoverlapping, and in bounds. Empty spans clear the layer. Stale layers
are ignored; decorations do not change text, dirty state, or Undo history. Multiple
owners can contribute layers; avoid assuming a private exclusive document renderer.

`on_editor_input(owner, callback)` can return a proposed text transformation before
ordinary typing/Enter/Backspace. Return nil to let normal input proceed. Proposed
edits use offsets from the supplied input version, plus the resulting anchor/head.
This is the hook used for paired delimiters, indentation, and deleting blank indentation.
It is not a general global keyboard interception API. Register commands for shortcuts.

## File workflows and generated output

`new_document`, `open_document`, `save_document`, `save_document_as`, and `close_document`
operate on a view and handle unsaved-change decisions. Optional Open paths skip the
chooser. Call `request_exit()` for the all-documents exit workflow. Use `document_request`
only when implementing a custom workflow: it exposes low-level inspect/save/new/open/
close/exit states, and requires document/version checks and appropriate confirmation.

`create_generated_editor` returns a read-only output buffer with `set_text(text, callback)`.
Updates replace the latest frame without building Undo history or dirty-file prompts.
Wait for completion before queuing another large update. Removing its last view releases
the generated buffer. Do not use `set_generated_text` to bypass read-only rules on an
ordinary user document.
