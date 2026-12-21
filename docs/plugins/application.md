# Application arguments and resources

[Plugin manual](README.md)

```lua
local arguments = editor.app.arguments()
local files, errors = editor.app.files()
local data_path = editor.app.resource_path("plugins/my_plugin/data.txt")
```

`arguments()` returns a fresh one-based array excluding the executable argument. Entries
retain native encoded bytes; Lua strings need not be UTF-8. `files()` returns absolute
UTF-8 document paths in argument order plus errors for unsupported paths. Non-option
arguments are files; plugin options use `--name=value`; `--` ends option recognition.

The startup snapshot is shared read-only by convention, and returned arrays are copies.
Changing an array does not change another plugin's arguments. The default plugin opens
the startup file list; a custom interface may implement a different policy. Avoid opening
the same list again merely because your feature subscribes to editor state.

`editor.app.executable` and `.working_directory` identify the executable and original
launch directory. Do not change the process's working directory to locate plugin assets.
Use `resource_path` for files distributed under the application root and the original
launch directory for user-relative paths. `resource_path` is a path resolver, not a sandbox.

`editor.open_file(path)` launches an existing file through its OS-associated application.
It does not open a document inside this editor. Use `open_document(view, callback, path)`
or a document-tab controller's `open(path)` for that. Launching an associated application
can fail; handle the error rather than assuming an application association exists.
