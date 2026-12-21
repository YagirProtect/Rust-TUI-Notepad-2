# Concepts and conventions

[Plugin manual](README.md)

## Three identities

| Identity | Meaning | Example |
| --- | --- | --- |
| UI node ID | A particular control and its lifetime | `owner`, `view`, `button.root` |
| Document ID | A text buffer shared by views | `state.document_id` |
| Document version | A particular revision of that buffer | `state.version` |

All are Lua integers, but they are not interchangeable. A scrollbar targets an editor
node, not a document. An event subscription's owner must be a live UI node. IDs are opaque;
do not invent them or assume they are consecutive. A new document replacing an editor's
buffer changes its document ID while retaining the view ID.

## Coordinate systems

- Document offsets are **zero-based Unicode scalar positions**, including one position
  for each LF between lines. They are not UTF-8 byte offsets or grapheme indexes.
- Ranges use `[start, end)`: start included, end excluded. Some options spell the end
  field as `range["end"]` because `end` is a Lua keyword.
- Active editor state reports line/column starting at **one**. Other position fields
  remain zero-based. Column counts characters, not displayed terminal cells.
- Layout sizes/positions use terminal cells. RGB channels and indexed colors use 0–255.
- Lua arrays and child/tab ordering use **one-based** indexes.

Lua `#text` counts bytes. For document offsets use `utf8.len(text)` or a document snapshot's
reported values. ASCII-only examples may have equal byte/character counts by coincidence.
An emoji sequence can consist of multiple scalar values; terminal grapheme rendering is
a different concern from document position arithmetic.

## Queued work and callbacks

Creating/updating a control queues a request. Receiving an ID does not mean the screen
has rendered it or that editor/document state is already available. Layout snapshots,
document reads, searches, and replacements arrive later through callbacks. Do not spin
waiting for them; return to the event loop.

Container bodies run immediately once. A later timer/callback has no implicit enclosing
container: pass `parent` explicitly. Never retain a document snapshot indefinitely and
apply offsets to an unrelated version. Include document ID/version when an API requests
them, and handle rejection or a nil result.

## Error conventions

Argument validation can raise a Lua error synchronously. Asynchronous operations report
`result, error` to their callback; a missing result is not success. UI command rejection
can happen after the originating callback has returned. Call `pcall` only when you have
a meaningful recovery action, and report enough context for a user to diagnose failure.

Read [Lifetime and errors](lifecycle.md) before writing recurring timers, document
subscriptions, or custom tabs that contain editable documents.
