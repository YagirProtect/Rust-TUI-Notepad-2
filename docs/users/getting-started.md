# Getting started

[Handbook](../README.md) · Next: [Editing](editing.md)

## Portable release layout

Extract a release archive into a writable directory. Keep the executable and `plugins`
directory together. On Linux/macOS, preserve or restore the executable permission:

```sh
chmod +x NOTEPAD2
./NOTEPAD2
```

The application is a terminal program. Windows may create a console window; an existing
terminal can host it as well. A Windows Terminal tab can use its profile icon even though
Explorer displays the icon embedded in the EXE.

## Build a checkout

Requirements: Rust 1.99+, Cargo, and native C/C++ build tools for vendored Lua.
Windows MSVC also needs the Windows SDK resource compiler. Linux needs a graphical
session for native file dialogs/clipboard; a terminal-only session still supports text
editing and manual path prompts. macOS uses the platform dialog backend on the main thread.

```sh
cargo build --locked
```

Before first launch, copy the plugin template:

```powershell
Copy-Item plugins/init.example.json plugins/init.json
cargo run --locked
```

```sh
cp plugins/init.example.json plugins/init.json
cargo run --locked
```

Without an initialization file, a valid installed `default` plugin is enabled automatically;
other discovered plugins remain disabled until configured. Lua is embedded, not a separate install.

## Open a document

Use File → Open or Ctrl+O. A graphical session uses the native chooser; without one,
enter a path in the editor's window. Cancel keeps the current document.

File paths can also be supplied at launch:

```powershell
NOTEPAD2.exe "C:\Documents\notes.txt" "C:\Documents\code.rs"
```

```sh
./NOTEPAD2 ./notes.txt './other file.rs'
./NOTEPAD2 -- -notes.txt
```

Each file opens in a separate tab. Missing/unreadable files show errors and do not stop
the remaining files from opening. Relative paths are resolved against the original
launch directory. Use `--` before filenames beginning with `-`; plugin options use
`--name=value`. The document API currently requires UTF-8 paths; unsupported native
paths are reported rather than silently changed.

## Where files live

| Item | Location |
| --- | --- |
| Plugins and activation order | `plugins/`, `plugins/init.json` under the application root |
| Editor settings | `editor.config` under the application root |
| Plugin preferences | `plugin_prefs.json` under the application root |
| Normal log | `logs/notepad2.log` beside the running executable |

Installed builds use resources beside the executable. Cargo development builds discover
the project root above `target`. The process's working directory is not changed.
Settings are portable; per-user OS configuration directories are not implemented.

Windows Open With can pass paths to this executable. No default-app button or automatic
association registration is part of the default editor UI. Linux desktop entries and
macOS application bundles are not installed. Finder open-document events and forwarding
files to an already running instance are not implemented; each launch starts a new process.
