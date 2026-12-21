# Your first plugin

[Plugin manual](README.md) · Next: [Concepts](concepts.md)

## 1. Create a folder

Create `plugins/hello/`. Each immediate subfolder is a plugin and needs both files:

```text
hello/
  data.json
  plugin.lua
```

`data.json`:

```json
{
  "name": "Hello",
  "version": "0.1.0",
  "description": "A button that updates a greeting.",
  "settings": { "greeting": "Hello" }
}
```

Name, version, and description are required strings. Name/version must be nonempty.
Descriptions displayed in the catalog are limited to 255 Unicode characters. `settings`
is optional and contains scalar defaults. It does not declare dependencies or permissions.

## 2. Write the entry script

```lua
local greeting = editor.prefs.get("hello.greeting", "Hello")
local label = editor.create_text(greeting, { region = "top" })
local button = editor.create_button({ region = "top", height = 1 }, function()
    editor.set_text(label, "Hello from a callback")
end)
editor.create_text("Say hello", { parent = button })
```

`editor` already exists. Do not import it. Button captions are child text controls; buttons
do not have an implicit caption. Retain the returned IDs for updates and event ownership.
This example can coexist with the default editor, but takes space from its top region.

## 3. Enable and restart

Add an entry to `plugins/init.json` or use Settings → Plugins:

```json
{
  "plugins": [
    { "folder": "default", "enabled": true },
    { "folder": "hello", "enabled": true }
  ]
}
```

Merge the entry into your existing list rather than replacing other plugins accidentally.
Restart. No recompilation is needed. A failed load appears in the plugin list and log;
healthy plugins continue loading.

## 4. Set up completion

Point your Lua editor/language server at the repository's `lua_api` directory as a library.
Do not execute the declaration file. For Lua Language Server, a workspace configuration
can contain:

```json
{
  "runtime.version": "Lua 5.4",
  "workspace.library": ["lua_api"],
  "diagnostics.globals": ["editor"]
}
```

Paths are relative to that workspace; adapt them when developing outside the repository.
IDE-specific configuration differs. The declaration file provides function, option,
callback, and returned-object types independently of a specific IDE.

## 5. Add modules

Put a module at `plugins/hello/format.lua`, return its API, and load it with
`require("hello.format")`. A directory module can use `hello/tools/init.lua` and
`require("hello.tools")`. Module names use letters, numbers, `_`, or `-`, separated
by dots. Modules are cached. Use [published APIs](interop.md) for explicit cross-plugin
dependencies instead of relying on accidental globals.
