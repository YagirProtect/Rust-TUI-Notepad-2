# NOTEPAD2

A terminal text editor with a Lua-powered interface, written in Rust. Documents,
transactions, Undo/Redo, and selections are independent of the terminal UI. Plugins
compose the editor's menus, tabs, windows, status bar, and language features.

**Status: pre-release.** Windows is the primary locally tested platform. Linux and
macOS use the same application code, with platform-specific terminal and desktop
integration. Desktop behavior still needs interactive checks on those systems.

![Application icon](assets/icon.svg)

![Application screen](assets/Screenshot_1.png)

## Features

- Multiple documents, draggable tabs, overflow menus, and independent editor views.
- Unicode text, selections, clipboard, Undo/Redo, and both scrollbar orientations.
- Find and Replace with multiline queries and replacements.
- Native file dialogs with terminal path entry when a graphical session is unavailable.
- Lua UI controls, commands, shortcuts, timers, document events, and versioned text decorations.
- Optional syntax highlighting, typing assistance, and colored delimiter pairs.
- Startup file arguments and a Windows executable icon.

## Start here

| I want to… | Read |
| --- | --- |
| Install, build, or open a document | [Getting started](docs/users/getting-started.md) |
| Learn editing and shortcuts | [Editing guide](docs/users/editing.md) |
| Write a plugin without learning the application implementation | [Plugin manual](docs/plugins/README.md) |
| Look up a Lua function or option | [Lua API reference](docs/plugins/api/README.md) |
| Change the application itself | [Developer guide](docs/development/README.md) |
| Build a distributable archive | [Release procedure](docs/development/release.md) |

## Build from source

Install Rust **1.99 or later**, a C/C++ toolchain for the embedded Lua build, and
the native tools described in [Getting started](docs/users/getting-started.md).

```sh
cargo build --locked
```

On the first checkout, copy `plugins/init.example.json` to `plugins/init.json`.
The template enables the normal editor and syntax plugins; demonstration plugins
remain disabled. Then run:

```sh
cargo run --locked -- "path/to/document.txt"
```

Lua is embedded; a standalone Lua interpreter is not needed. Keep the `plugins`
directory with a distributed executable. Release archives use a portable writable
directory for settings; this project does not install into system application folders.

## Configuration and trust

Plugin activation and order take effect after restart. Plugins execute trusted code
with access to local files and OS facilities: execution limits are recovery aids,
not a sandbox. Install plugins only from sources you trust.

Local settings and media are excluded from release archives. The optional Bad Apple
example is separate from installed plugins. Its ready-to-play ASCII frames are included
in the source repository; binary release archives omit them. No video file is included.
See [third-party notices](THIRD_PARTY.md).

## License

Project source and documentation are available under the [MIT License](LICENSE).
Dependencies and externally downloaded media retain their own licenses.
