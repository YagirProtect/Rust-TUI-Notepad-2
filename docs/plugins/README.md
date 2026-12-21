# Plugin author manual

[Handbook](../README.md) · [API reference](api/README.md) · [Examples](../../examples/plugins/README.md)

This track is about writing Lua plugins. You do not need the editor's implementation
language, source tree, or terminal backend to use these APIs. All examples target the
embedded Lua 5.4 environment. The API is pre-release and may change with an editor update.

## Reading order

1. [Create your first plugin](quick-start.md): files, manifest, activation, and IDE hints.
2. [Concepts](concepts.md): IDs, coordinates, asynchronous work, and ownership.
3. [Compose an interface](ui.md): layout, styles, controls, windows, and tabs.
4. [Work with documents](documents.md): events, reads, search, replacement, and highlighting.
5. [Commands and shortcuts](commands.md).
6. [Settings and custom settings windows](settings.md).
7. [Lifetime and errors](lifecycle.md).
8. [Cooperate with other plugins](interop.md).
9. [Application arguments and resources](application.md).
10. [Debug a plugin](debugging.md).
11. [Complete function reference](api/README.md) and [types/options](api/types.md).

Use the annotated `lua_api/editor.lua` file as an IDE library, never as a module to execute.
The examples directory contains installable plugin folders. The reference contains a
call example for every documented function; walkthroughs show the surrounding lifecycle.

## What a plugin can do

Create UI, register commands and shortcuts, run timers, observe documents/editor state,
read versioned text, decorate it, replace literal matches, and participate in file
workflows. Plugins can publish named APIs and consume APIs from earlier plugins.

Document text is not a general mutable table. Editor controls own cursor/selection state;
ordinary edits use the normal editor input and replacement APIs. Generated editors are
separate read-only buffers for live output. Removing a UI node does not run a save workflow.

## Contract boundary

Plugins are trusted code in a shared environment. Activation/order changes need a restart.
There is no package manager, isolation sandbox, automatic dependency solver, filesystem
watcher, worker Lua thread, or hot reload. A menu, default document tab host, or status bar
is not guaranteed when its provider is disabled. Declare dependencies in your README and
document the required load order.
