# Cooperating plugins

[Plugin manual](README.md)

Publish a named table after creating the provider's state:

```lua
editor.plugins.export("my_tools", {
    show = function(message)
        -- Provider-owned behavior.
    end,
})
```

A later consumer loads it explicitly:

```lua
local tools = editor.plugins.require("my_tools")
tools.show("Hello")
```

Duplicate exports and missing providers raise errors. The manifest has no dependency
solver: describe requirements and set the correct order in `init.json`. For an optional
provider, catch the missing API with `pcall` and provide a real fallback.

## Default interface exports

```lua
local host = editor.plugins.require("default")
local item = host.status_bar:add_button({ text = "Tools" }, function()
    editor.message_box({ title = "Tools", text = "Hello",
        buttons = {{id = "ok", text = "OK"}}, cancel = "ok" }, function() end)
end)
local tab = host.create_tab({ title = "My output" }, function()
    editor.create_text("Any controls can live here")
end)
```

The host exports `create_tab` and its `status_bar` instance. Hosted tabs provide
`is_open`, `set_title`, `select`, and `close`. The tab body runs once; later content
updates should use retained control IDs. Use generated editors for disposable live text.
For editable document controls, own the save/close workflow before removing their UI.

## Syntax exports

`editor.plugins.require("syntax")` offers `set_language(document_id, language)`,
`get_language(document_id)`, and `get_analysis(document_id)`. Languages are `auto`,
`text`, `rs`, `cs`, `yaml`, `ini`, `lua`, `js`, `html`, `toml`, `json`, `c`, and `php`.
Analysis is available only when its version and language match current plugin state.
Its text/token data is shared read-only; copy data before changing it.

The delimiter provider exports `refresh()` and `destroy()` as `syntax_delimiters`.
Destroy is a feature-specific teardown, not a general plugin unloading mechanism.
It removes its settings factory, document owner/subscription, button, and scheduled-work
participation; already scheduled callbacks check their stopped state.
