# Commands and shortcuts

[Plugin manual](README.md)

A command has a stable string name and a callback. A key binding maps a chord and
context to a command. There is one command namespace; namespace your names by plugin.

```lua
editor.register_command("hello.show", function()
    editor.message_box({
        title = "Hello", text = "Command invoked",
        buttons = {{ id = "ok", text = "OK" }}, cancel = "ok",
    }, function() end)
end)
local binding = editor.bind_key("Ctrl+Alt+K", "hello.show", {
    context = "global", allow_repeat = false,
})
```

Contexts are `global` and `editor`. With an active visible editor, editor bindings take
precedence, then global bindings. Calling `run_command(name)` directly queues the command
without checking binding context. Editor commands still validate their own active view.

Duplicate/empty command names raise errors. Binding an unknown command fails. A chord
already bound in the same context requires `replace = true`; that is an intentional
override, not an automatic plugin priority mechanism. Keep the returned binding ID for
`unbind_key(binding)`. `unregister_command(name)` removes its associated bindings and
pending named invocations as well. There is no automatic command owner tied to a UI node.

```lua
editor.run_command("hello.show")
-- During an explicit feature shutdown:
editor.unbind_key(binding)
editor.unregister_command("hello.show")
```

A matched shortcut consumes the key even when it causes no text changes or fails.
Release events do not invoke commands; repeat requires `allow_repeat = true`. Exact
chords take precedence over layout-derived alternatives. Terminals may intercept or
fail to distinguish keys; bindings cannot recover events the terminal never sends.

The shipped editor commands include `editor.select_all`, `editor.copy`, `editor.cut`,
`editor.paste`, `editor.undo`, and `editor.redo`. The default plugin additionally registers
`file.new`, `file.open`, `file.save`, `file.save_as`, `tabs.next`, `tabs.previous`,
`app.exit`, `app.settings`, `app.plugins`, `editor.find`, and `editor.replace`.
Those default-plugin commands are not available when that plugin is disabled.
