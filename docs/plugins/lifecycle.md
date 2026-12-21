# Lifetime, scheduling, and recovery

[Plugin manual](README.md)

## Owners and teardown

Subscriptions to editor state, document events, layout, input transforms, and document
reads belong to a UI owner. Removing it releases those subscriptions and pending work.
Use nil to unsubscribe where accepted. Removing an arbitrary UI subtree is not equivalent
to closing a document through its save-confirmation workflow.

Timers and named commands belong to the interpreter, not automatically to a window.
There is no timer-cancellation handle. Give recurring work an explicit lifetime:

```lua
local running = true
local window, content = editor.window({ title = "Clock" }, function() end, function()
    running = false
end)
local label = editor.create_text("", { parent = content })
local function tick()
    if not running then return end
    editor.set_text(label, os.date("%H:%M:%S"))
    editor.after(1000, tick)
end
tick()
-- For programmatic close: set running=false before editor.close_window(window).
```

Hosted tabs have `tab:is_open()` for the same purpose. Keep closure state local and
release native resources such as open files on every shutdown/error path.

## Execution limits

Callbacks and timers execute on the UI thread. `after` schedules a callback once; it
does not create a background thread. `now_ms` is monotonic elapsed time, not a wall clock.
Use `os.date` for clock display and elapsed time for animation scheduling.

Startup execution has a shared budget of 2 seconds or 100 million instructions. A callback
has 500 milliseconds or 25 million instructions. Checks occur every 1000 instructions;
nested callbacks inherit the active budget. A budget error interrupts ordinary Lua loops
and rejects queued effects. It does not make blocking native calls interruptible or impose
a memory cap. Keep callbacks short and schedule incremental work.

## What rolls back

An error discards queued effects and newly created handlers/requests/timers, and restores
command registration changes covered by the callback checkpoint. Failed startup also
restores selected top-level globals/API tables, module-cache entries, plugin exports,
and custom-settings registrations. The failed plugin remains visible with its load error;
other plugins continue.

Arbitrary nested shared-table mutations, modifications to existing registrations outside
the checkpoint, already-completed filesystem/OS work, and user-created native resources
are not generally reversible. A plugin must clean up its own completed external effects.
This recovery boundary is not a sandbox or a guarantee of transactional arbitrary Lua code.

## Restart policy

All enabled entry scripts run in configured order at startup. `require` caches module
results. Editing an entry/module, toggling a plugin, or reordering plugins needs a restart.
Unlisted folders stay disabled. Missing folders are skipped; broken manifests/scripts are
reported per plugin. Never assume your provider loaded merely because it is enabled.
