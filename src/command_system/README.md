# Command registry and dispatch

`CommandSystem` owns named handlers, context/chord bindings, and pending names. Handlers
have one contract: `Fn(&mut CommandContext) -> io::Result<bool>`, where bool requests redraw.
There is no separate built-in/plugin command category.

The composition root creates editor defaults. Bindings choose editor context first when
a visible editor is focused, then global context. A match consumes input even when no
redraw occurs. Direct named execution bypasses binding context; handlers validate their own
preconditions. Repeat requires an explicit binding flag; release events are ignored.

Dispatch releases the registry borrow before invoking a handler so callbacks can modify
registrations. Lua-backed handlers keep weak runtime/registry links to avoid ownership
cycles. A callback checkpoint can restore registry state while preserving monotonically
increasing IDs. Commands queued during dispatch wait for the next pass.

Unhandled Esc requests the all-document exit workflow; it does not bypass dirty checks.
See [Lua command contract](../../docs/plugins/commands.md).
